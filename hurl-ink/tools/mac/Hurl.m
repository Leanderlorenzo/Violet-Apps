#import <Cocoa/Cocoa.h>
#ifndef CREATURE
#define CREATURE 0
#endif
#import <QuartzCore/QuartzCore.h>
#import <AudioToolbox/AudioToolbox.h>
extern void audio_start(void);
extern void audio_clear(void);
extern void audio_fill(float *data,size_t count);
static void fillAudio(void *ref, AudioQueueRef queue, AudioQueueBufferRef buf) {
    audio_fill((float *)buf->mAudioData,buf->mAudioDataBytesCapacity/sizeof(float));
    buf->mAudioDataByteSize=buf->mAudioDataBytesCapacity;
    AudioQueueEnqueueBuffer(queue,buf,0,NULL);
}
static AudioQueueRef createAudio(void) {
    audio_start();
    AudioStreamBasicDescription fmt={48000,kAudioFormatLinearPCM,kAudioFormatFlagsNativeFloatPacked,8,1,8,2,32,0};
    AudioQueueRef queue=NULL;
    if(AudioQueueNewOutput(&fmt,fillAudio,NULL,NULL,NULL,0,&queue)) return NULL;
    for(int i=0;i<3;i++){
        AudioQueueBufferRef buf;
        if(AudioQueueAllocateBuffer(queue,256*8,&buf)){
            AudioQueueDispose(queue,true);
            return NULL;
        }
        fillAudio(NULL,queue,buf);
    }
    return queue;
}
extern void init(size_t height, uint8_t level);
extern void reset(int stage);
extern void blur(void);
extern int at_rest(void);
extern void display_density(size_t scale);
extern void contact(int id, int phase, float x, float y);
extern int jump_click(float x,float y);
extern const uint32_t *tick(float dt,float dx,float dy,float mx,float my,int flags);

@interface GameView : NSView <NSWindowDelegate> {
    NSMutableSet<NSString *> *keys;
    CFTimeInterval last, lastAim;
    NSPoint aim;
    BOOL steering, left, right, hit, paused;
    int selection;
    CGColorSpaceRef space;
    NSRect scene;
    AudioQueueRef audio;
}
@end

@implementation GameView
- (instancetype)initWithFrame:(NSRect)rect {
    if ((self=[super initWithFrame:rect])) {
        keys=[NSMutableSet new];
        init(800,CREATURE?11:3);
        audio=createAudio();
        space=CGColorSpaceCreateWithName(kCGColorSpaceSRGB);
        NSTimer *timer=[NSTimer timerWithTimeInterval:1./60. target:self selector:@selector(step:) userInfo:nil repeats:YES];
        [[NSRunLoop mainRunLoop] addTimer:timer forMode:NSRunLoopCommonModes];
    }
    return self;
}
- (void)dealloc { if(audio) AudioQueueDispose(audio,true); CGColorSpaceRelease(space); }
- (BOOL)acceptsFirstResponder { return YES; }
- (BOOL)acceptsFirstMouse:(NSEvent*)event { return YES; }
- (void)step:(NSTimer*)timer {
    if (self.window.isKeyWindow && !paused) {
        if (!hit && !steering && !selection && !keys.count && at_rest() && CACurrentMediaTime()-last<.047) return;
        [self setNeedsDisplay:YES];
    }
}
- (void)clearControls {
    audio_clear();steering=left=right=hit=NO;selection=0;last=lastAim=0;[keys removeAllObjects];
    contact(-2,4,0,0);
}
- (void)windowDidResignKey:(NSNotification*)n { [self clearControls];blur();if(audio)AudioQueuePause(audio); }
- (void)windowDidBecomeKey:(NSNotification*)n { last=0;[self.window makeFirstResponder:self];if(audio)AudioQueueStart(audio,NULL); }
- (void)choose:(NSInteger)stage {
    [self clearControls];reset((int)stage);paused=NO;[self setNeedsDisplay:YES];
}
- (void)stage:(NSMenuItem*)item { [self choose:item.tag]; }
- (void)gun:(NSMenuItem*)item { selection=(int)item.tag;paused=NO; }
- (void)pausePlay:(id)sender { [self clearControls];paused=!paused; }
- (NSString*)key:(NSEvent*)e {
    switch (e.keyCode) {
        case 123: return @"a"; case 124: return @"d";
        case 125: return @"s"; case 126: return @"w";
        case 53: return @"p";case 51:return @"back";
    }
    return e.charactersIgnoringModifiers.lowercaseString ?: @"";
}
- (void)keyDown:(NSEvent*)e {
    if(e.isARepeat)return;
    NSString *k=[self key:e];
    if([k isEqual:@"back"]||[k isEqual:@"o"]||[k isEqual:@"j"]||[k isEqual:@"k"]){
        [self choose:[k isEqual:@"back"]?-1:[k isEqual:@"o"]?0:[k isEqual:@"j"]?1:2];return;
    }
    NSNumber *action=@{@"1":@1,@"2":@2,@"3":@3,@"e":@4,@"r":@5,@"c":@6,@"n":@8}[k];
    if(action){selection=action.intValue;paused=NO;return;}
    if([k isEqual:@"p"]){[self pausePlay:nil];return;}
    if([k isEqual:@"f"]){[self.window toggleFullScreen:nil];return;}
    if([k isEqual:@" "])hit=YES;
    paused=NO;[keys addObject:k];
}
- (void)keyUp:(NSEvent*)e { [keys removeObject:[self key:e]]; }

- (void)mouseMoved:(NSEvent*)e {
    NSPoint p=[self convertPoint:e.locationInWindow fromView:nil];
    if(scene.size.width<1)return;
    aim=NSMakePoint(360*(p.x-scene.origin.x)/scene.size.width,800*(1.-(p.y-scene.origin.y)/scene.size.height));
    lastAim=CACurrentMediaTime();
}
- (void)sendContact:(int)phase {
    lastAim=0;
    contact(-2,phase,aim.x,aim.y);[self setNeedsDisplay:YES];
}
- (void)mouseDragged:(NSEvent*)e {
    [self mouseMoved:e];
    if (steering) [self sendContact:2];
}
- (void)rightMouseDragged:(NSEvent*)e { [self mouseMoved:e]; }
- (void)mouseDown:(NSEvent*)e {
    [self mouseMoved:e];paused=NO;
    steering=!([keys containsObject:@"w"] || [keys containsObject:@"a"] ||
               [keys containsObject:@"s"] || [keys containsObject:@"d"]);
    if (steering) [self sendContact:1];
    else if (!jump_click(aim.x,aim.y)) left=hit=YES;
}
- (void)rightMouseDown:(NSEvent*)e { [self mouseMoved:e];right=YES;paused=NO; }
- (void)mouseUp:(NSEvent*)e {
    if (steering) {
        [self mouseMoved:e];
        [self sendContact:3];
    }
    steering=left=NO;
}
- (void)rightMouseUp:(NSEvent*)e { right=NO; }
- (void)drawRect:(NSRect)dirty {
    NSRect b=self.bounds;
    CGFloat zoom=MIN(b.size.width/360.,b.size.height/800.);
    scene=NSMakeRect((b.size.width-360*zoom)/2,(b.size.height-800*zoom)/2,360*zoom,800*zoom);
    CFTimeInterval now=CACurrentMediaTime();
    float dt=(!last||paused||!self.window.isKeyWindow)?0:MIN(.08,now-last);
    last=now;
    float dx=(int)[keys containsObject:@"d"]-(int)[keys containsObject:@"a"];
    float dy=(int)[keys containsObject:@"s"]-(int)[keys containsObject:@"w"];
    int flags=((left||right||now-lastAim<1.15)?1:0)|((hit||left||[keys containsObject:@" "])?4:0)|(selection<<4);
    // Keep input in game coordinates while matching the window's pixel grid.
    size_t density=MIN(2,MAX(1,ceil(zoom*self.window.backingScaleFactor-0.001)));
    display_density(density);
    const size_t width=360*density, height=800*density;
    const uint32_t *pixels=tick(dt,dx,dy,aim.x,aim.y,flags);
    hit=NO;selection=0;
    CGDataProviderRef provider=CGDataProviderCreateWithData(NULL,pixels,width*height*4,NULL);
    CGImageRef img=CGImageCreate(width,height,8,32,width*4,space,kCGBitmapByteOrder32Little|kCGImageAlphaNoneSkipFirst,provider,NULL,true,kCGRenderingIntentDefault);
    CGContextRef ctx=NSGraphicsContext.currentContext.CGContext;
    CGContextSetRGBFillColor(ctx,0,0,0,1);
    CGContextFillRect(ctx,NSRectToCGRect(b));
    CGContextDrawImage(ctx,NSRectToCGRect(scene),img);
    CGImageRelease(img);CGDataProviderRelease(provider);
}
@end

@interface App : NSObject <NSApplicationDelegate>
@property(strong) NSWindow *window;
@end
@implementation App
- (BOOL)applicationShouldTerminateAfterLastWindowClosed:(NSApplication*)app {return YES;}
- (void)applicationDidFinishLaunching:(NSNotification*)note {
    NSRect r=NSScreen.mainScreen.visibleFrame;
    CGFloat w=MIN(540.,MIN(NSWidth(r)*.9,(NSHeight(r)-68)*.45));
    self.window=[[NSWindow alloc] initWithContentRect:NSMakeRect(0,0,w,w*800./360.) styleMask:NSWindowStyleMaskTitled|NSWindowStyleMaskClosable|NSWindowStyleMaskResizable|NSWindowStyleMaskMiniaturizable backing:NSBackingStoreBuffered defer:NO];
    NSWindow *win=self.window;
    win.title=CREATURE?@"Dead Air · Creature":@"Dead Air";win.releasedWhenClosed=NO;
    win.contentAspectRatio=NSMakeSize(360,800);win.contentMinSize=NSMakeSize(234,520);
    win.collectionBehavior=NSWindowCollectionBehaviorFullScreenPrimary;
    win.acceptsMouseMovedEvents=YES;
    GameView *view=[[GameView alloc] initWithFrame:win.contentView.bounds];
    win.contentView=view;win.delegate=view;
    NSMenu *bar=[[NSMenu alloc] init];
    NSMenu *appMenu=[[NSMenu alloc] initWithTitle:@"Dead Air"];
    [bar addItemWithTitle:@"Dead Air" action:nil keyEquivalent:@""].submenu=appMenu;
    [appMenu addItemWithTitle:@"Quit Dead Air" action:@selector(terminate:) keyEquivalent:@"q"];
    NSMenu *game=[[NSMenu alloc] initWithTitle:@"Game"];
    [bar addItemWithTitle:@"Game" action:nil keyEquivalent:@""].submenu=game;
    [game addItemWithTitle:@"Pause or Resume" action:@selector(pausePlay:) keyEquivalent:@"p"].target=view;
    NSInteger stage=-1;
    for(NSString *name in @[@"Restart Maze",@"The Corridor",@"The Junction",@"The Vault",@"The Passage",@"The Annex",@"The Atrium"]){
        NSMenuItem *item=[game addItemWithTitle:name action:@selector(stage:) keyEquivalent:@[@"\b",@"o",@"j",@"k",@"l",@"i",@"u"][stage+1]];
        item.target=view;item.tag=stage++;
    }
    [game addItem:[NSMenuItem separatorItem]];
    NSInteger pick=1;
    for(NSString *name in @[@"Whisper · Silenced Pistol",@"Fan · Spread",@"Lance · Piercing",@"Cycle Pattern",@"Reload",@"Pistol or Creature",@"Next Maze"]){
        NSMenuItem *item=[game addItemWithTitle:name action:@selector(gun:) keyEquivalent:@[@"1",@"2",@"3",@"e",@"r",@"c",@"n"][pick-1]];
        item.target=view;item.tag=pick==7?8:pick;pick++;
    }
    [game addItem:[NSMenuItem separatorItem]];
    [game addItemWithTitle:@"Toggle Full Screen" action:@selector(toggleFullScreen:) keyEquivalent:@"f"].target=win;
    [game addItemWithTitle:@"Close" action:@selector(performClose:) keyEquivalent:@"w"].target=win;
    NSApp.mainMenu=bar;
    [win center];[win makeKeyAndOrderFront:nil];[win makeFirstResponder:view];
    [NSApp activateIgnoringOtherApps:YES];
}
@end
int main(void) {
    @autoreleasepool {
        [NSApplication sharedApplication];[NSApp setActivationPolicy:NSApplicationActivationPolicyRegular];
        App *delegate=[App new];NSApp.delegate=delegate;[NSApp run];
    }
    return 0;
}
