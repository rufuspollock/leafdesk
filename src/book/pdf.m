#import <AppKit/AppKit.h>
#import <PDFKit/PDFKit.h>

static NSString *stringValue(id value) {
    return [value isKindOfClass:NSString.class] ? value : @"";
}

static NSDictionary *documentInfo(PDFDocument *doc, BOOL extractText) {
    NSMutableArray *pages = [NSMutableArray arrayWithCapacity:doc.pageCount];
    for (NSUInteger index = 0; index < doc.pageCount; index++) {
        @autoreleasepool {
            PDFPage *page = [doc pageAtIndex:index];
            [pages addObject:@{
                @"label":page.label ?: [@(index+1) stringValue],
                @"text":extractText && doc.allowsCopying ? stringValue(page.string) : @""
            }];
        }
    }
    return @{@"pages":pages, @"title":stringValue(doc.documentAttributes[PDFDocumentTitleAttribute]),
             @"author":stringValue(doc.documentAttributes[PDFDocumentAuthorAttribute])};
}

// Draw one page at display resolution. PDFPage applies precisely the page rotation
// and crop transform we use below to align the selectable text with this image.
static NSString *pageImage(PDFPage *page, CGSize size) {
    CGFloat scale = MIN(2.4, 2400.0 / MAX(size.width, size.height));
    size_t width = MAX(1, ceil(size.width * scale)), height = MAX(1, ceil(size.height * scale));
    CGColorSpaceRef rgb = CGColorSpaceCreateDeviceRGB();
    CGContextRef ctx = CGBitmapContextCreate(NULL, width, height, 8, 0, rgb,
                                              (CGBitmapInfo)kCGImageAlphaNoneSkipLast);
    CGColorSpaceRelease(rgb);
    if (!ctx) return nil;
    CGContextSetRGBFillColor(ctx, 1, 1, 1, 1);
    CGContextFillRect(ctx, CGRectMake(0, 0, width, height));
    CGContextScaleCTM(ctx, width / size.width, height / size.height);
    [page drawWithBox:kPDFDisplayBoxCropBox toContext:ctx];
    CGImageRef image = CGBitmapContextCreateImage(ctx);
    CGContextRelease(ctx);
    if (!image) return nil;
    NSBitmapImageRep *rep = [[NSBitmapImageRep alloc] initWithCGImage:image];
    CGImageRelease(image);
    NSData *jpeg = [rep representationUsingType:NSBitmapImageFileTypeJPEG properties:@{NSImageCompressionFactor:@0.9}];
    return [jpeg base64EncodedStringWithOptions:0];
}

static NSDictionary *renderPage(PDFDocument *doc, NSUInteger index) {
    if (index >= doc.pageCount) return @{@"error":@"PDF page is out of range."};
    PDFPage *page = [doc pageAtIndex:index];
    CGAffineTransform matrix = [page transformForBox:kPDFDisplayBoxCropBox];
    CGRect box = CGRectApplyAffineTransform([page boundsForBox:kPDFDisplayBoxCropBox], matrix);
    if (CGRectIsEmpty(box) || !isfinite(box.size.width) || !isfinite(box.size.height)) {
        return @{@"error":@"The PDF page has invalid dimensions."};
    }
    NSString *image = pageImage(page, box.size);
    if (!image) return @{@"error":@"Could not draw the PDF page."};
    NSString *text = doc.allowsCopying ? stringValue(page.string) : @"";
    NSMutableArray *words = [NSMutableArray array];
    NSRegularExpression *wordPattern = [NSRegularExpression regularExpressionWithPattern:@"\\S+" options:0 error:nil];
    [wordPattern enumerateMatchesInString:text options:0 range:NSMakeRange(0, text.length)
                               usingBlock:^(NSTextCheckingResult *match, NSMatchingFlags flags, BOOL *stop) {
        (void)flags; (void)stop;
        NSRange range = match.range;
        if (NSMaxRange(range) > page.numberOfCharacters) return;
        PDFSelection *selection = [page selectionForRange:range];
        if (!selection) return;
        CGRect rect = CGRectApplyAffineTransform([selection boundsForPage:page], matrix);
        if (CGRectIsEmpty(rect) || !CGRectIntersectsRect(box,rect)) return;
        NSString *word = [text substringWithRange:range];
        NSString *separator = @"";
        if (NSMaxRange(range) < text.length) {
            unichar next = [text characterAtIndex:NSMaxRange(range)];
            separator = [[NSCharacterSet newlineCharacterSet] characterIsMember:next] ? @"\n" : @" ";
        }
        // The overlay uses the same standard font as CSS. Scale its advance to
        // the source PDF's actual word width, including proportional fonts.
        // Find the baseline from the first and last glyph. Some landscape PDFs
        // rotate the media box and the text independently.
        NSInteger rotation = (page.rotation % 360 + 360) % 360;
        if (range.length > 1) {
            CGRect first = CGRectApplyAffineTransform([page characterBoundsAtIndex:range.location], matrix);
            CGRect last = CGRectApplyAffineTransform([page characterBoundsAtIndex:NSMaxRange(range)-1], matrix);
            CGFloat dx = CGRectGetMidX(last) - CGRectGetMidX(first);
            CGFloat dy = CGRectGetMidY(first) - CGRectGetMidY(last); // screen space
            if (fabs(dy) > fabs(dx)) rotation = dy > 0 ? 90 : 270;
            else if (dx > 0) rotation = 0;
            else if (rotation != 180) rotation = 0; // upright right-to-left script
        }
        BOOL vertical = rotation == 90 || rotation == 270;
        CGFloat pointSize = MAX(1.0, vertical ? rect.size.width : rect.size.height);
        CGFloat length = vertical ? rect.size.height : rect.size.width;
        CGFloat x = rotation == 90 || rotation == 180 ? CGRectGetMaxX(rect) : CGRectGetMinX(rect);
        CGFloat y = rotation == 180 || rotation == 270 ? CGRectGetMinY(rect) : CGRectGetMaxY(rect);
        NSFont *font = [NSFont fontWithName:@"Helvetica" size:pointSize];
        CGFloat advance = [word sizeWithAttributes:@{NSFontAttributeName:font}].width;
        [words addObject:@{@"text":word,@"separator":separator,
            @"rotation":@(rotation), @"left":@((x-CGRectGetMinX(box))*100/box.size.width),
            @"top":@((CGRectGetMaxY(box)-y)*100/box.size.height),
            @"size":@(pointSize*100/box.size.width), @"scale":@(advance>0?length/advance:1.0)}];
    }];
    return @{@"image":image,@"width":@(box.size.width),@"height":@(box.size.height),@"words":words};
}

// A non-negative page selects the rich layout path. The caller owns the returned
// strdup buffer. All PDFKit objects stay on the calling thread.
char *leafdesk_pdf(const char *path, intptr_t pageIndex, bool extractText) {
    @autoreleasepool {
        @try {
            NSURL *url = [NSURL fileURLWithFileSystemRepresentation:path isDirectory:NO relativeToURL:nil];
            PDFDocument *doc = [[PDFDocument alloc] initWithURL:url];
            NSDictionary *result;
            if (!doc) result = @{@"error":@"Could not open this PDF."};
            else if ([doc isLocked]) result = @{@"error":@"This PDF is password protected."};
            else if (pageIndex >= 0) result = renderPage(doc, (NSUInteger)pageIndex);
            else result = documentInfo(doc, extractText);
            NSData *json = [NSJSONSerialization dataWithJSONObject:result options:0 error:nil];
            if (!json) return NULL;
            return strndup(json.bytes, json.length);
        } @catch (NSException *exception) {
            NSData *json = [NSJSONSerialization dataWithJSONObject:@{@"error":exception.reason ?: @"Could not read the PDF."} options:0 error:nil];
            return json ? strndup(json.bytes,json.length) : NULL;
        }
    }
}
