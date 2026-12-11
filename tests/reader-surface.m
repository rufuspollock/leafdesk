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
static NSString *reply(NSDictionary *msg) {
    NSMutableDictionary *note=[msg mutableCopy]; note[@"id"]=@"n1";
    return [[NSString alloc] initWithData:[NSJSONSerialization dataWithJSONObject:@{@"id":@"n1",@"notes":@[note]} options:0 error:nil] encoding:NSUTF8StringEncoding];
}
static void receive(void *ctx,const char *raw) {
    NSDictionary *msg=[NSJSONSerialization JSONObjectWithData:[[NSString stringWithUTF8String:raw] dataUsingEncoding:NSUTF8StringEncoding] options:0 error:nil];
    if ([msg[@"action"] isEqual:@"ready"] && step==0) {
        step++;
        // Select across inline emphasis and a paragraph break, then ask for a margin note.
        run(@"leafdesk.init({ids:['ch'],titles:['Field notes'],notes:[],size:18,"
             "look:{vars:{'--wash':'#dfe6fa','--ink':'#1f3fbf','--paper':'#fbfbf8'},dark:false,theme:'margin',mode:'light',themes:[]},"
             "page:{index:0,source:'A real test',html:'<p>🙂 A <em>long</em> phrase.</p><p>Another paragraph.</p>'}});"
             "let a=document.querySelector('em').firstChild,b=document.querySelectorAll('p')[1].firstChild,r=new Range();"
             "r.setStart(a,0);r.setEnd(b,7);getSelection().removeAllRanges();getSelection().addRange(r);"
             "leafdesk.command('annotate');",nil);
    } else if ([msg[@"action"] isEqual:@"save"] && step==1) {
        step++;
        check([msg[@"exact"] isEqual:@"long phrase.Another"],@"Selection spans inline emphasis and a paragraph break");
        check([msg[@"start"] intValue]==4,@"Unicode code-point selector offset");
        if (failed) return;
        // The saved highlight opens its note for writing in the margin; type into it.
        run([NSString stringWithFormat:@"leafdesk.saved(%@);let t=document.querySelector('.mnote.edit textarea');"
             "if(!t)throw Error('no margin editor');t.value='Keep this idea';t.dispatchEvent(new Event('input',{bubbles:true}));"
             "leafdesk.setFontSize(22);if(getComputedStyle(document.documentElement).getPropertyValue('--type')!=='22px')throw Error('font size');"
             "document.querySelector('.mnote.edit textarea').value",reply(msg)],^(id typed){
            check([typed isEqual:@"Keep this idea"],@"A note being written survives a change of type size");
        });
    } else if ([msg[@"action"] isEqual:@"save"] && step==2) {
        step++;
        check([msg[@"body"] isEqual:@"Keep this idea"],@"The note is saved as it is typed");
        check([msg[@"id"] isEqual:@"n1"],@"The note is saved onto its own highlight");
        if (failed) return;
        run([NSString stringWithFormat:@"leafdesk.saved(%@);document.querySelector('.mnote textarea').blur();"
             "let marks=[...document.querySelectorAll('#highlights i')].filter(n=>n.getBoundingClientRect().width>0),"
             "note=document.querySelector('.mnote'),first=Math.min(...marks.map(n=>n.getBoundingClientRect().top));"
             "[marks.length,Math.abs(note.getBoundingClientRect().top-first),note.querySelector('.body')?.textContent||'',"
             "note.getBoundingClientRect().left-document.querySelector('#text').getBoundingClientRect().right]",reply(msg)],^(id r){
            check([r[0] integerValue]>=2,@"The highlight is washed on both paragraphs after reflow");
            check([r[1] doubleValue]<8,@"The margin note sits level with the first line of its highlight");
            check([r[2] isEqual:@"Keep this idea"],@"The margin note shows what was written");
            check([r[3] doubleValue]>0,@"The margin note is beside the column, not in it");
            if (failed) return;
            [web takeSnapshotWithConfiguration:nil completionHandler:^(NSImage *image,NSError *error) {
                check(!error && image!=nil,@"WebKit produced a rendered image");
                if (failed) return;
                NSBitmapImageRep *pixels=[NSBitmapImageRep imageRepWithData:image.TIFFRepresentation];
                NSInteger washed=0;
                for (NSInteger y=0;y<pixels.pixelsHigh;y+=3) for (NSInteger x=0;x<pixels.pixelsWide;x+=3) {
                    NSColor *color=[[pixels colorAtX:x y:y] colorUsingColorSpace:NSColorSpace.sRGBColorSpace];
                    if(color.redComponent>.84 && color.redComponent<.91 && color.greenComponent>.87 && color.greenComponent<.93 &&
                       color.blueComponent>.95) washed++;
                }
                check(washed>20,@"Saved selection has a visible blue wash in the WebKit snapshot");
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
    NSWindow *window=[[NSWindow alloc] initWithContentRect:NSMakeRect(0,0,1200,700) styleMask:NSWindowStyleMaskBorderless backing:NSBackingStoreBuffered defer:NO];
    NSString *html=[NSString stringWithContentsOfFile:[NSString stringWithUTF8String:argv[1]] encoding:NSUTF8StringEncoding error:nil];
    NSString *style=[NSString stringWithContentsOfFile:[NSString stringWithUTF8String:argv[3]] encoding:NSUTF8StringEncoding error:nil];
    html=[html stringByReplacingOccurrencesOfString:@"/* STYLES */" withString:style];
    NSString *script=[NSString stringWithContentsOfFile:[NSString stringWithUTF8String:argv[2]] encoding:NSUTF8StringEncoding error:nil];
    void *host=ld_reader_create((__bridge void *)window.contentView,html.UTF8String,script.UTF8String,NULL,receive,released);
    ld_reader_frame(host,0,0,1200,700);
    web=(WKWebView *)window.contentView.subviews.lastObject;
    NSDate *deadline=[NSDate dateWithTimeIntervalSinceNow:20];
    while (!finished && deadline.timeIntervalSinceNow>0) [[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:.03]];
    ld_reader_destroy(host);
    if (!finished || failed) { if (!finished) NSLog(@"Timed out at step %u",step); return 1; }
    puts("PASS WebKit selection, margin note entry, reflow and wash.");
    return 0;
} }
