// Moving a file to the Trash through Foundation, so it can be put back from the Finder.
#import <Foundation/Foundation.h>

bool leafdesk_trash(const char *path) {
    @autoreleasepool {
        NSURL *url = [NSURL fileURLWithPath:[NSString stringWithUTF8String:path]];
        NSError *error = nil;
        return [[NSFileManager defaultManager] trashItemAtURL:url resultingItemURL:nil error:&error];
    }
}
