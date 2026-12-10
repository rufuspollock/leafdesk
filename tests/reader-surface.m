// Compile with the native reader shim to exercise the shipped JavaScript in WebKit.
// Run scripts/test-reader-surface.sh from a logged-in macOS session.
#import <AppKit/AppKit.h>
#import <WebKit/WebKit.h>

extern void *ld_reader_create(void *, const char *, const char *, void *, void (*)(void *,const char *),void (*)(void *));
extern void ld_reader_frame(void *,double,double,double,double);
extern void ld_reader_destroy(void *);

static WKWebView *web;
static unsigned step;
static BOOL finished, failed;
static void check(BOOL condition,NSString *message) {
    if (!condition) { NSLog(@"FAIL: %@",message); failed=YES; finished=YES; }
}
static void run(NSString *js,void (^done)(id)) {
    [web evaluateJavaScript:js completionHandler:^(id result,NSError *error) {
        check(error==nil,error.localizedDescription);
        if (!failed && done) done(result);
    }];
}
static void released(void *ctx) {}
static void receive(void *ctx,const char *raw) {
    NSDictionary *msg=[NSJSONSerialization JSONObjectWithData:[[NSString stringWithUTF8String:raw] dataUsingEncoding:NSUTF8StringEncoding] options:0 error:nil];
    if ([msg[@"action"] isEqual:@"ready"] && step==0) {
        step++;
        run(@"leafdesk.init({ids:['ch'],titles:['Field notes'],notes:[],page:{index:0,source:'A real test',html:'<p>🙂 A <em>long</em> phrase.</p><p>Another paragraph.</p>'}});"
             "let a=document.querySelector('em').firstChild,b=document.querySelectorAll('p')[1].firstChild,r=new Range();"
             "r.setStart(a,0);r.setEnd(b,7);getSelection().removeAllRanges();getSelection().addRange(r);"
             "leafdesk.command('annotate');document.querySelector('textarea').value='Keep this idea';"
             "leafdesk.setFontSize(24);if(getComputedStyle(document.documentElement).getPropertyValue('--type')!=='24px')throw Error('font size');leafdesk.setTheme('datadeck');[getComputedStyle(document.querySelector('#text')).fontFamily,"
             "document.querySelector('textarea').value,document.querySelector('#quote').textContent]",^(id state){
            check([state[0] containsString:@"Aile"],@"DataDeck applies Iosevka prose");
            check([state[1] isEqual:@"Keep this idea"],@"Unsubmitted note survives theme switch");
            check([state[2] isEqual:@"long phrase.Another"],@"Selected quote survives theme switch");
            if (!failed) run(@"leafdesk.setTheme('serif');document.querySelector('form').requestSubmit();",nil);
        });
    } else if ([msg[@"action"] isEqual:@"save"] && step==1) {
        step++;
        check([msg[@"exact"] isEqual:@"long phrase.Another"],@"Selection spans inline emphasis and a paragraph break");
        check([msg[@"start"] intValue]==4,@"Unicode code-point selector offset");
        check([msg[@"body"] isEqual:@"Keep this idea"],@"Note editor submission");
        if (failed) return;
        NSMutableDictionary *note=[msg mutableCopy]; note[@"id"]=@"n1";
        NSString *json=[[NSString alloc] initWithData:[NSJSONSerialization dataWithJSONObject:@{@"id":@"n1",@"notes":@[note]} options:0 error:nil] encoding:NSUTF8StringEncoding];
        run([NSString stringWithFormat:@"leafdesk.saved(%@);leafdesk.setFontSize(22);document.querySelector('.jump').click();[...document.querySelectorAll('#highlights i.active')].filter(n=>n.getBoundingClientRect().width>0).length",json],^(id r){
            check([r integerValue]>=3,@"Click saved note paints all three text fragments after reflow");
            if (failed) return;
            [web takeSnapshotWithConfiguration:nil completionHandler:^(NSImage *image,NSError *error) {
                check(!error && image!=nil,@"WebKit produced a rendered image");
                if (failed) return;
                NSBitmapImageRep *pixels=[NSBitmapImageRep imageRepWithData:image.TIFFRepresentation];
                NSInteger tinted=0;
                for (NSInteger y=0;y<pixels.pixelsHigh;y+=3) for (NSInteger x=0;x<pixels.pixelsWide;x+=3) {
                    NSColor *color=[[pixels colorAtX:x y:y] colorUsingColorSpace:NSColorSpace.sRGBColorSpace];
                    if(color.redComponent>.94 && color.greenComponent>.73 && color.greenComponent<.88 &&
                       color.blueComponent>.45 && color.blueComponent<.65) tinted++;
                }
                check(tinted>20,@"Saved selection has visible amber ink in the WebKit snapshot");
                finished=YES;
            }];
        });
    }
}
int main(int argc,const char *argv[]) { @autoreleasepool {
    if (argc!=4) return 2;
    [NSApplication sharedApplication];
    [NSApp setActivationPolicy:NSApplicationActivationPolicyAccessory];
    [NSApp finishLaunching];
    NSWindow *window=[[NSWindow alloc] initWithContentRect:NSMakeRect(0,0,800,600) styleMask:NSWindowStyleMaskBorderless backing:NSBackingStoreBuffered defer:NO];
    NSString *html=[NSString stringWithContentsOfFile:[NSString stringWithUTF8String:argv[1]] encoding:NSUTF8StringEncoding error:nil];
    NSString *style=[NSString stringWithContentsOfFile:[NSString stringWithUTF8String:argv[3]] encoding:NSUTF8StringEncoding error:nil];
    html=[html stringByReplacingOccurrencesOfString:@"/* STYLES */" withString:style];
    NSString *script=[NSString stringWithContentsOfFile:[NSString stringWithUTF8String:argv[2]] encoding:NSUTF8StringEncoding error:nil];
    void *host=ld_reader_create((__bridge void *)window.contentView,html.UTF8String,script.UTF8String,NULL,receive,released);
    ld_reader_frame(host,0,0,800,600);
    web=(WKWebView *)window.contentView.subviews.lastObject;
    NSDate *deadline=[NSDate dateWithTimeIntervalSinceNow:20];
    while (!finished && deadline.timeIntervalSinceNow>0) [[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:.03]];
    ld_reader_destroy(host);
    if (!finished || failed) { if (!finished) NSLog(@"Timed out at step %u",step); return 1; }
    puts("PASS WebKit selection, note entry, reflow and exact passage recovery.");
    return 0;
} }
