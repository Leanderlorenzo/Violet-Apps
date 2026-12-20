// Mac playback shell. All pixels and sounds come from the Violet game.
#import <AppKit/AppKit.h>
#import <AudioToolbox/AudioToolbox.h>
#include <stdatomic.h>
extern void moon_event(void *, int, int, int);
extern const unsigned int *moon_draw(void *);
static void *player;
static _Atomic unsigned head, tail;
static int16_t ring[16384];
// All counts below are interleaved samples (two per frame).
enum { BlockSamples = 960, BlockBytes = BlockSamples * sizeof(int16_t) };
size_t moon_buffered(void) { return atomic_load(&head) - atomic_load(&tail); }
void moon_audio(const int16_t *samples, size_t n) {
    unsigned h = atomic_load(&head);
    if (h - atomic_load(&tail) + n > 12000)
        return;
    for (size_t i = 0; i < n; i++)
        ring[(h + i) & 16383] = samples[i];
    atomic_store(&head, h + (unsigned)n);
}
static void output(void *u, AudioQueueRef q, AudioQueueBufferRef b) {
    unsigned t = atomic_load(&tail), n = MIN((unsigned)BlockSamples, atomic_load(&head) - t);
    int16_t *dest = b->mAudioData;
    for (unsigned i = 0; i < n; i++)
        dest[i] = ring[(t + i) & 16383];
    atomic_store(&tail, t + n);
    memset(dest + n, 0, (BlockSamples - n) * sizeof(*dest));
    b->mAudioDataByteSize = BlockBytes;
    AudioQueueEnqueueBuffer(q, b, 0, NULL);
}
static void initAudio(void) {
    AudioStreamBasicDescription desc = {48000,
                                        kAudioFormatLinearPCM,
                                        kLinearPCMFormatFlagIsSignedInteger |
                                            kLinearPCMFormatFlagIsPacked,
                                        4,
                                        1,
                                        4,
                                        2,
                                        16,
                                        0};
    AudioQueueRef q;
    if (AudioQueueNewOutput(&desc, output, NULL, NULL, NULL, 0, &q))
        return;
    for (int j = 0; j < 3; j++) {
        AudioQueueBufferRef b;
        if (AudioQueueAllocateBuffer(q, BlockBytes, &b))
            return;
        output(NULL, q, b);
    }
    AudioQueueStart(q, NULL);
}
@interface RangeView : NSView <NSWindowDelegate, NSApplicationDelegate>
@end
@implementation RangeView
- (BOOL)acceptsFirstResponder {
    return YES;
}
- (BOOL)isOpaque {
    return YES;
}
- (void)keyDown:(NSEvent *)e {
    if (e.modifierFlags & NSEventModifierFlagCommand) {
        if (e.keyCode == 12)
            [NSApp terminate:nil];
        if (e.keyCode == 13)
            [self.window performClose:nil];
        if (e.keyCode == 46)
            [self.window miniaturize:nil];
        return;
    }
    if (!e.isARepeat)
        moon_event(player, 4, e.keyCode, 0);
}
- (void)keyUp:(NSEvent *)e {
    moon_event(player, 5, e.keyCode, 0);
}
- (void)send:(NSEvent *)e kind:(int)k {
    NSPoint v = [self convertPoint:e.locationInWindow fromView:nil];
    NSSize s = self.bounds.size;
    moon_event(player, k, (int)round(v.x * 720 / s.width), (int)round(1600 - v.y * 1600 / s.height));
    self.needsDisplay = YES;
}
- (void)mouseDown:(NSEvent *)e {
    [self send:e kind:1];
}
- (void)mouseDragged:(NSEvent *)e {
    [self send:e kind:2];
}
- (void)mouseUp:(NSEvent *)e {
    [self send:e kind:3];
}
- (void)windowDidResignKey:(NSNotification *)notice {
    moon_event(player, 6, 0, 0);
}
- (void)windowDidBecomeKey:(NSNotification *)notice {
    moon_event(player, 7, 0, 0);
}
- (void)windowWillClose:(NSNotification *)n {
    [NSApp terminate:self];
}
- (void)tick:(NSTimer *)timer {
    if (self.window.isVisible && self.window.isKeyWindow)
        self.needsDisplay = YES;
}
- (void)drawRect:(NSRect)dirty {
    const unsigned int *data = moon_draw(player);
    CGColorSpaceRef cs = CGColorSpaceCreateDeviceRGB();
    CGDataProviderRef dp = CGDataProviderCreateWithData(NULL, data, 720 * 1600 * 4, NULL);
    CGImageRef im = CGImageCreate(720, 1600, 8, 32, 2880, cs,
                                  kCGBitmapByteOrder32Little | kCGImageAlphaNoneSkipFirst, dp, NULL,
                                  true, kCGRenderingIntentDefault);
    CGContextRef ctx = NSGraphicsContext.currentContext.CGContext;
    CGContextSetInterpolationQuality(ctx, kCGInterpolationHigh);
    CGContextDrawImage(ctx, self.bounds, im);
    CGImageRelease(im);
    CGDataProviderRelease(dp);
    CGColorSpaceRelease(cs);
}
@end
void moon_run(void *app) {
    @autoreleasepool {
        player = app;
        [NSApplication sharedApplication];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyRegular];
        NSRect work = NSScreen.mainScreen.visibleFrame;
        CGFloat height = MIN(1120, floor(work.size.height - 65)), width = height * .45;
        NSRect start = NSMakeRect(work.origin.x + (work.size.width - width) * .5,
                                  work.origin.y + (work.size.height - height) * .5 - 11, width, height);
        NSWindow *win = [[NSWindow alloc]
            initWithContentRect:start
                      styleMask:NSWindowStyleMaskTitled | NSWindowStyleMaskClosable |
                                NSWindowStyleMaskMiniaturizable | NSWindowStyleMaskResizable
                        backing:NSBackingStoreBuffered
                          defer:NO];
        win.title = @"High Moon Dead Run";
        win.collectionBehavior = NSWindowCollectionBehaviorFullScreenNone;
        win.contentAspectRatio = NSMakeSize(9, 20);
        win.contentMinSize = NSMakeSize(270, 600);
        win.releasedWhenClosed = NO;
        RangeView *view = [[RangeView alloc] initWithFrame:NSMakeRect(0, 0, width, height)];
        win.contentView = view;
        win.delegate = view;
        NSApp.delegate = view;
        NSMenu *menu = [NSMenu new];
        NSMenuItem *item = [NSMenuItem new];
        [menu addItem:item];
        NSMenu *sub = [NSMenu new];
        [sub addItemWithTitle:@"Hide High Moon Dead Run" action:@selector(hide:) keyEquivalent:@"h"];
        [sub addItemWithTitle:@"Quit High Moon Dead Run" action:@selector(terminate:) keyEquivalent:@"q"];
        item.submenu = sub;
        NSApp.mainMenu = menu;
        [win makeFirstResponder:view];
        [win makeKeyAndOrderFront:nil];
        [NSApp activateIgnoringOtherApps:YES];
        initAudio();
        NSTimer *timer = [NSTimer timerWithTimeInterval:1. / 60.
                                                 target:view
                                               selector:@selector(tick:)
                                               userInfo:nil
                                                repeats:YES];
        [[NSRunLoop mainRunLoop] addTimer:timer forMode:NSRunLoopCommonModes];
        [NSApp run];
    }
}
