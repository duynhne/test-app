#import <AppKit/AppKit.h>

// Synchronous, main thread only. The GPUI view is borrowed for this call.
void loi_panel(void *raw, int pinned, double height) {
    NSWindow *panel = ((__bridge NSView *)raw).window;
    if (!panel || ![NSThread isMainThread]) return;
    panel.hidesOnDeactivate = NO;
    panel.level = pinned ? NSFloatingWindowLevel : NSNormalWindowLevel;
    panel.collectionBehavior = NSWindowCollectionBehaviorCanJoinAllSpaces | NSWindowCollectionBehaviorFullScreenAuxiliary;
    panel.styleMask |= NSWindowStyleMaskResizable;
    panel.acceptsMouseMovedEvents = YES;
    if (height > 0) {
        NSRect frame = panel.frame;
        frame.size.height = height;
        [panel setFrame:frame display:YES];
    }
}
