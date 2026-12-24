// A test aid, used only when LEAFDESK_REMOTE is set: lets a script photograph and resize the
// window so the screens can be checked against the mockups without anyone at the keyboard.
#import <AppKit/AppKit.h>
#import <WebKit/WebKit.h>
#include <dlfcn.h>

static NSWindow *mainWindow(void) {
    NSWindow *best = nil;
    for (NSWindow *window in NSApp.windows)
        if (window.isVisible && (!best || window.frame.size.width > best.frame.size.width)) best = window;
    return best;
}

bool ld_remote_shot(const char *path) {
    NSWindow *window = mainWindow();
    typedef CGImageRef (*Capture)(CGRect, uint32_t, uint32_t, uint32_t);
    Capture capture = (Capture)dlsym(RTLD_DEFAULT, "CGWindowListCreateImage");
    if (!window || !capture) return false;
    // This window only, without its shadow, at the screen's own resolution.
    CGImageRef image = capture(CGRectNull, 1 << 3, (uint32_t)window.windowNumber, (1 << 0) | (1 << 3));
    if (!image) return false;
    NSBitmapImageRep *rep = [[NSBitmapImageRep alloc] initWithCGImage:image];
    CGImageRelease(image);
    NSData *png = [rep representationUsingType:NSBitmapImageFileTypePNG properties:@{}];
    return [png writeToFile:[NSString stringWithUTF8String:path] atomically:YES];
}

// A window hidden behind others is not redrawn until something forces it; a resize does.
void ld_remote_nudge(double by) {
    NSWindow *window = mainWindow();
    if (!window) return;
    NSRect frame = window.frame;
    frame.size.width += by;
    [window setFrame:frame display:YES];
}

void ld_remote_resize(double width, double height) {
    NSWindow *window = mainWindow();
    if (!window) return;
    NSRect frame = window.frame;
    frame.origin.y += frame.size.height - height;
    frame.size = NSMakeSize(width, height);
    [window setFrame:frame display:YES];
}

// A click at a point measured from the window's top left, sent to this window only. The
// pointer on screen does not move.
void ld_remote_click(double x, double y, int count) {
    NSWindow *window = mainWindow();
    if (!window) return;
    NSPoint at = NSMakePoint(x, window.contentView.frame.size.height - y);
    NSTimeInterval now = NSProcessInfo.processInfo.systemUptime;
    [window sendEvent:[NSEvent mouseEventWithType:NSEventTypeMouseMoved location:at modifierFlags:0 timestamp:now windowNumber:window.windowNumber context:nil eventNumber:0 clickCount:0 pressure:0]];
    for (int n = 1; n <= count; n++) {
        [window sendEvent:[NSEvent mouseEventWithType:NSEventTypeLeftMouseDown location:at modifierFlags:0 timestamp:now windowNumber:window.windowNumber context:nil eventNumber:0 clickCount:n pressure:1]];
        [window sendEvent:[NSEvent mouseEventWithType:NSEventTypeLeftMouseUp location:at modifierFlags:0 timestamp:now windowNumber:window.windowNumber context:nil eventNumber:0 clickCount:n pressure:0]];
    }
}

// Real key presses, sent to whatever has the keyboard in this window: letters as typed,
// \r for Return, \e for Escape.
// Types each character as a key press. The arrow characters AppKit uses for its arrow
// keys (U+F700 to U+F703) are sent as those keys, and ⌘ before a character holds Command.
void ld_remote_press(const char *text) {
    NSWindow *window = mainWindow();
    NSString *keys = [NSString stringWithUTF8String:text];
    NSEventModifierFlags held = 0;
    for (NSUInteger i = 0; i < keys.length; i++) {
        NSString *key = [keys substringWithRange:NSMakeRange(i, 1)];
        unichar c = [key characterAtIndex:0];
        if (c == 0x2318) { held = NSEventModifierFlagCommand; continue; }
        unsigned short code = c == '\r' ? 36 : c == 27 ? 53 : 0;
        NSEventModifierFlags flags = held;
        if (c >= 0xF700 && c <= 0xF703) {
            code = (unsigned short[]){126, 125, 123, 124}[c - 0xF700];
            flags |= NSEventModifierFlagFunction | NSEventModifierFlagNumericPad;
        } else if (held && c >= 'a' && c <= 'z') {
            code = (unsigned short[]){0,11,8,2,14,3,5,4,34,38,40,37,46,45,31,35,12,15,1,17,32,9,13,7,16,6}[c - 'a'];
        }
        for (NSNumber *type in @[@(NSEventTypeKeyDown), @(NSEventTypeKeyUp)])
            [NSApp sendEvent:[NSEvent keyEventWithType:type.unsignedIntegerValue location:NSZeroPoint modifierFlags:flags timestamp:NSProcessInfo.processInfo.systemUptime windowNumber:window.windowNumber context:nil characters:key charactersIgnoringModifiers:key isARepeat:NO keyCode:code]];
        held = 0;
    }
}

static WKWebView *page(NSView *view) {
    if ([view isKindOfClass:WKWebView.class] && !view.hidden) return (WKWebView *)view;
    for (NSView *child in view.subviews) {
        WKWebView *found = page(child);
        if (found) return found;
    }
    return nil;
}
// The reading page as WebKit itself draws it, which works even when the window is covered
// and the window capture would show a stale or empty page.
void ld_remote_page(const char *path) {
    WKWebView *web = page(mainWindow().contentView);
    if (!web) return;
    NSString *to = [NSString stringWithUTF8String:path];
    [web takeSnapshotWithConfiguration:nil completionHandler:^(NSImage *image, NSError *error) {
        if (!image || error) return;
        NSBitmapImageRep *rep = [NSBitmapImageRep imageRepWithData:image.TIFFRepresentation];
        [[rep representationUsingType:NSBitmapImageFileTypePNG properties:@{}] writeToFile:to atomically:YES];
    }];
}
