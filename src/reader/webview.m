#import <AppKit/AppKit.h>
#import <WebKit/WebKit.h>
#import <objc/message.h>

typedef void (*Receive)(void *, const char *);
typedef void (*Release)(void *);

// AppKit and GPUI both use logical points. Only AppKit's origin may differ.
static NSRect readerFrame(NSView *parent, CGFloat x, CGFloat y, CGFloat w, CGFloat h) {
    return NSMakeRect(x, parent.isFlipped ? y : NSHeight(parent.bounds) - y - h, w, h);
}

@interface LDReaderView : WKWebView
@property(nonatomic, copy) void (^receiveFile)(NSURL *);
@end

@implementation LDReaderView
- (NSArray<NSURL *> *)files:(id<NSDraggingInfo>)sender {
    return [sender.draggingPasteboard readObjectsForClasses:@[NSURL.class]
        options:@{NSPasteboardURLReadingFileURLsOnlyKey:@YES}];
}
- (NSDragOperation)draggingEntered:(id<NSDraggingInfo>)sender {
    return [self files:sender].count ? NSDragOperationCopy : [super draggingEntered:sender];
}
- (NSDragOperation)draggingUpdated:(id<NSDraggingInfo>)sender {
    return [self files:sender].count ? NSDragOperationCopy : [super draggingUpdated:sender];
}
- (BOOL)performDragOperation:(id<NSDraggingInfo>)sender {
    NSURL *file = [self files:sender].firstObject;
    if (file) { self.receiveFile(file); return YES; }
    return [super performDragOperation:sender];
}
@end

@interface LDReaderHost : NSObject <WKScriptMessageHandler, WKNavigationDelegate>
@property(nonatomic, strong) LDReaderView *web;
@property(nonatomic) void *context;
@property(nonatomic) Receive receive;
@property(nonatomic) Release releaseContext;
// The page says when a note or the find bar has the caret.
@property(nonatomic) BOOL typing;
@property(nonatomic, strong) id keys;
@end
@implementation LDReaderHost
- (void)send:(id)object {
    NSData *data = [NSJSONSerialization dataWithJSONObject:object options:0 error:nil];
    if (data) self.receive(self.context, [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding].UTF8String);
}
- (void)userContentController:(WKUserContentController *)controller didReceiveScriptMessage:(WKScriptMessage *)message {
    if (!message.frameInfo.mainFrame || ![message.body isKindOfClass:NSDictionary.class]) return;
    if ([message.body[@"action"] isEqual:@"typing"]) {
        self.typing = [message.body[@"on"] boolValue];
        return;
    }
    if ([message.body[@"action"] isEqual:@"external"]) {
        NSString *s = message.body[@"url"];
        if (![s isKindOfClass:NSString.class]) return;
        NSURL *url = [NSURL URLWithString:s];
        if (url.host.length && [@[@"https",@"http"] containsObject:url.scheme.lowercaseString]) {
            [[NSWorkspace sharedWorkspace] openURL:url];
        }
        return;
    }
    [self send:message.body];
}
- (void)webView:(WKWebView *)webView decidePolicyForNavigationAction:(WKNavigationAction *)action decisionHandler:(void (^)(WKNavigationActionPolicy))decision {
    // All publications are sanitized content in our single document. Follow internal
    // references in the reader, and never navigate the bridge to a publisher's URL.
    BOOL initial = action.navigationType == WKNavigationTypeOther && [action.request.URL.absoluteString isEqual:@"about:blank"];
    decision(initial ? WKNavigationActionPolicyAllow : WKNavigationActionPolicyCancel);
}
- (void)webViewWebContentProcessDidTerminate:(WKWebView *)webView {
    [self send:@{@"action":@"terminated"}];
}
- (void)dealloc {
    if (self.releaseContext) self.releaseContext(self.context);
}
@end

void *ld_reader_create(void *nsView, const char *html, const char *script, void *context, Receive receive, Release release) {
    LDReaderHost *host = [[LDReaderHost alloc] init];
    host.context = context; host.receive = receive; host.releaseContext = release;
    WKWebViewConfiguration *config = [[WKWebViewConfiguration alloc] init];
    config.websiteDataStore = [WKWebsiteDataStore nonPersistentDataStore];
    [config.userContentController addUserScript:[[WKUserScript alloc] initWithSource:[NSString stringWithUTF8String:script] injectionTime:WKUserScriptInjectionTimeAtDocumentEnd forMainFrameOnly:YES]];
    [config.userContentController addScriptMessageHandler:host name:@"leafdesk"];
    LDReaderView *web = [[LDReaderView alloc] initWithFrame:NSZeroRect configuration:config];
    host.web = web;
    web.navigationDelegate = host;
    web.allowsMagnification = NO;
    __weak LDReaderHost *weakHost = host;
    web.receiveFile = ^(NSURL *url) { if (url.path) [weakHost send:@{@"action":@"open",@"path":url.path}]; };
    [web registerForDraggedTypes:@[NSPasteboardTypeFileURL]];
    // While a note or the find bar has the caret, the keyboard belongs to the page. GPUI's
    // view sees every key first as a key equivalent and would otherwise take ⌘V for adding
    // a book and keep the page from cutting, copying, pasting or undoing, and it runs arrow
    // keys through its own text input. Other ⌘ shortcuts still reach the app.
    host.keys = [NSEvent addLocalMonitorForEventsMatchingMask:NSEventMaskKeyDown handler:^NSEvent *(NSEvent *event) {
        LDReaderHost *strong = weakHost;
        LDReaderView *page = strong.web;
        NSResponder *first = page.window.firstResponder;
        if (!strong.typing || event.window != page.window || page.hidden ||
            ![first isKindOfClass:NSView.class] || ![(NSView *)first isDescendantOf:page]) return event;
        NSEventModifierFlags mods = event.modifierFlags & NSEventModifierFlagDeviceIndependentFlagsMask;
        if (!(mods & NSEventModifierFlagCommand)) {
            [page keyDown:event];
            return nil;
        }
        if ((mods & (NSEventModifierFlagControl | NSEventModifierFlagOption)) == 0) {
            NSString *key = event.charactersIgnoringModifiers.lowercaseString;
            BOOL shift = (mods & NSEventModifierFlagShift) != 0;
            // Straight to the page: through the responder chain an unanswered action would
            // reach GPUI's application delegate, which takes it for a menu item.
            if ([key isEqual:@"z"]) {
                if (shift) [page.undoManager redo]; else [page.undoManager undo];
                return nil;
            }
            SEL edit = [key isEqual:@"v"] ? @selector(paste:) : [key isEqual:@"c"] ? @selector(copy:)
                : [key isEqual:@"x"] ? @selector(cut:) : [key isEqual:@"a"] ? @selector(selectAll:) : NULL;
            if (edit && [page respondsToSelector:edit]) {
                ((void (*)(id, SEL, id))objc_msgSend)(page, edit, page);
                return nil;
            }
        }
        return event;
    }];
    NSView *parent = (__bridge NSView *)nsView;
    [parent addSubview:web];
    [web loadHTMLString:[NSString stringWithUTF8String:html] baseURL:nil];
    return (__bridge_retained void *)host;
}

void ld_reader_frame(void *view, double x, double y, double w, double h) {
    LDReaderView *web = ((__bridge LDReaderHost *)view).web;
    NSRect rect = readerFrame(web.superview, x, y, w, h);
    if (!NSEqualRects(web.frame, rect)) web.frame = rect;
}
// Gives the page the keyboard, for typing in its find bar.
void ld_reader_focus(void *view) {
    LDReaderView *web = ((__bridge LDReaderHost *)view).web;
    [web.window makeFirstResponder:web];
}
void ld_reader_visible(void *view, bool visible) {
    LDReaderView *web = ((__bridge LDReaderHost *)view).web;
    web.hidden = !visible;
}
void ld_reader_eval(void *view, const char *script) {
    BOOL said = getenv("LEAFDESK_REMOTE") != NULL;
    [((__bridge LDReaderHost *)view).web evaluateJavaScript:[NSString stringWithUTF8String:script] completionHandler:^(id result, NSError *error) {
        // Only the test remote reads this back; a reader's page never fails aloud.
        if (said && error) NSLog(@"page: %@", error.userInfo[@"WKJavaScriptExceptionMessage"] ?: error.localizedDescription);
        else if (said && [result isKindOfClass:NSString.class]) NSLog(@"page: %@", result);
    }];
}
void ld_reader_destroy(void *view) {
    LDReaderHost *host = (__bridge_transfer LDReaderHost *)view;
    if (host.keys) [NSEvent removeMonitor:host.keys];
    host.keys = nil;
    [host.web.configuration.userContentController removeScriptMessageHandlerForName:@"leafdesk"];
    [host.web stopLoading];
    [host.web removeFromSuperview];
    host.web = nil;
}

// A formatted copy: HTML for browsers (Substack, Gmail), RTF for Mac apps (Mail, Notes, Pages),
// and plain Markdown for everything else.
void ld_clipboard_rich(const char *html, const char *plain) {
    NSString *markup = [NSString stringWithUTF8String:html];
    NSString *text = [NSString stringWithUTF8String:plain];
    NSPasteboard *board = NSPasteboard.generalPasteboard;
    [board clearContents];
    [board setString:markup forType:NSPasteboardTypeHTML];
    NSString *page = [NSString stringWithFormat:
        @"<html><head><meta charset=\"utf-8\"><style>body{font-family:-apple-system,Helvetica;font-size:13px}"
        "blockquote{margin:0 0 12px 24px;font-style:italic}</style></head><body>%@</body></html>", markup];
    NSAttributedString *styled = [[NSAttributedString alloc]
        initWithHTML:[page dataUsingEncoding:NSUTF8StringEncoding]
        documentAttributes:nil];
    if (styled) {
        NSData *rtf = [styled RTFFromRange:NSMakeRange(0, styled.length)
            documentAttributes:@{NSDocumentTypeDocumentAttribute: NSRTFTextDocumentType}];
        if (rtf) [board setData:rtf forType:NSPasteboardTypeRTF];
    }
    [board setString:text forType:NSPasteboardTypeString];
}
