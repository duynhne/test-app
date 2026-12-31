#import <AppKit/AppKit.h>

// Synchronous, main thread only. The GPUI view is borrowed for this call.
void loi_panel(void *raw, int pinned, double height) {
    if (!raw || ![NSThread isMainThread]) return;
    NSWindow *panel = ((__bridge NSView *)raw).window;
    if (!panel) return;
    panel.hidesOnDeactivate = NO;
    panel.level = pinned ? NSFloatingWindowLevel : NSNormalWindowLevel;
    panel.collectionBehavior = NSWindowCollectionBehaviorCanJoinAllSpaces | NSWindowCollectionBehaviorFullScreenAuxiliary;
    // Adding Resizable may recreate the native controls. Do this once, then
    // hide all three buttons. GPUI owns the title, drag regions and close action.
    if (!(panel.styleMask & NSWindowStyleMaskResizable)) {
        panel.styleMask |= NSWindowStyleMaskResizable;
    }
    panel.movable = YES;
    panel.acceptsMouseMovedEvents = YES;
    panel.titleVisibility = NSWindowTitleHidden;
    panel.titlebarAppearsTransparent = YES;
    [panel standardWindowButton:NSWindowCloseButton].hidden = YES;
    [panel standardWindowButton:NSWindowMiniaturizeButton].hidden = YES;
    [panel standardWindowButton:NSWindowZoomButton].hidden = YES;
    if (height <= 0) return;

    // The user controls width. GPUI controls height, anchored at the bottom.
    NSRect frame = panel.frame;
    if (height > panel.maxSize.height) panel.maxSize = NSMakeSize(panel.maxSize.width, height);
    panel.minSize = NSMakeSize(520, height);
    panel.maxSize = NSMakeSize(panel.maxSize.width, height);
    frame.size.height = height;
    if (panel.screen) {
        NSRect visible = panel.screen.visibleFrame;
        frame.origin.y = MAX(NSMinY(visible), MIN(frame.origin.y, NSMaxY(visible) - height));
    }
    if (!NSEqualRects(panel.frame, frame)) [panel setFrame:frame display:YES];
}
