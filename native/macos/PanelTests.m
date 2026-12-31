#import <AppKit/AppKit.h>
#import <assert.h>
void loi_panel(void *, int, double);

// Run on the main thread with an offscreen panel. No screen recording.
int main(void) {
    @autoreleasepool {
        [NSApplication sharedApplication];
        NSPanel *panel = [[NSPanel alloc] initWithContentRect:NSMakeRect(120, 150, 680, 346)
            styleMask:NSWindowStyleMaskTitled | NSWindowStyleMaskFullSizeContentView |
                      NSWindowStyleMaskNonactivatingPanel | NSWindowStyleMaskResizable
            backing:NSBackingStoreBuffered defer:NO];
        panel.movable = NO;
        void *view = (__bridge void *)panel.contentView;
        CGFloat bottom = NSMinY(panel.frame);
        for (NSNumber *size in @[@346, @118, @94, @346]) {
            CGFloat height = size.doubleValue;
            loi_panel(view, 1, height);
            assert(panel.movable && panel.level == NSFloatingWindowLevel);
            assert(panel.styleMask & NSWindowStyleMaskNonactivatingPanel);
            assert(panel.styleMask & NSWindowStyleMaskResizable);
            assert(fabs(NSHeight(panel.frame) - height) < 1);
            assert(fabs(NSMinY(panel.frame) - bottom) < 1);
            assert(fabs(NSWidth(panel.frame) - 680) < 1);
            for (NSNumber *n in @[@(NSWindowCloseButton), @(NSWindowMiniaturizeButton), @(NSWindowZoomButton)]) {
                NSButton *button = [panel standardWindowButton:n.unsignedIntegerValue];
                assert(!button || button.hidden);
            }
        }
        loi_panel(view, 0, 0);
        assert(panel.level == NSNormalWindowLevel && fabs(NSHeight(panel.frame) - 346) < 1);
    }
    return 0;
}
