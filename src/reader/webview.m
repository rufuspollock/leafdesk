#import <AppKit/AppKit.h>
#import <WebKit/WebKit.h>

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
@end
@implementation LDReaderHost
- (void)send:(id)object {
    NSData *data = [NSJSONSerialization dataWithJSONObject:object options:0 error:nil];
    if (data) self.receive(self.context, [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding].UTF8String);
}
- (void)userContentController:(WKUserContentController *)controller didReceiveScriptMessage:(WKScriptMessage *)message {
    if (!message.frameInfo.mainFrame || ![message.body isKindOfClass:NSDictionary.class]) return;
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
    [host.web.configuration.userContentController removeScriptMessageHandlerForName:@"leafdesk"];
    [host.web stopLoading];
    [host.web removeFromSuperview];
    host.web = nil;
}
