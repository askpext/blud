#import <Foundation/Foundation.h>
#import <IOBluetooth/IOBluetooth.h>

// Keep discovery, channel lifetime and delegate callbacks on the same run loop.
// Rust calls these functions from the radio worker only.
@interface BludLink : NSObject <IOBluetoothRFCOMMChannelDelegate>
@property(strong) IOBluetoothRFCOMMChannel *channel;
@property(strong) NSMutableData *pending;
@property BOOL closed;
@end
@implementation BludLink
- (void)rfcommChannelData:(IOBluetoothRFCOMMChannel *)channel data:(void *)bytes length:(size_t)n {
    if (self.pending.length + n > 131072) { self.closed=YES; return; }
    [self.pending appendBytes:bytes length:n];
}
- (void)rfcommChannelClosed:(IOBluetoothRFCOMMChannel *)channel { self.closed=YES; }
@end

static uint64_t identifier(IOBluetoothDevice *dev){
    const BluetoothDeviceAddress *address=[dev getAddress];
    if (!address) return 0;
    uint64_t id64=0;
    for(int i=0;i<6;i++)id64=(id64<<8)|address->data[i];
    return id64;
}

void blud_list(void *ctx,void (*found)(void *,uint64_t,const char *,int)){
    @autoreleasepool{
        for(IOBluetoothDevice *d in [IOBluetoothDevice pairedDevices]){
            NSString *name=[d name];
            if(name && identifier(d))found(ctx,identifier(d),name.UTF8String,[d isConnected]);
        }
    }
}
void *blud_open(uint64_t addr,const unsigned char *uuid){
    @autoreleasepool{
        for(IOBluetoothDevice *d in [IOBluetoothDevice pairedDevices]){
            if(identifier(d)!=addr || ![d isConnected]) continue;
            IOBluetoothSDPUUID *service=[IOBluetoothSDPUUID uuidWithBytes:uuid length:16];
            IOBluetoothSDPServiceRecord *record=[d getServiceRecordForUUID:service];
            BluetoothRFCOMMChannelID cid=0;
            if(!record || [record getRFCOMMChannelID:&cid]!=kIOReturnSuccess || cid==0) continue;
            BludLink *link=[BludLink new];
            link.pending=[NSMutableData data];
            IOBluetoothRFCOMMChannel *channel=nil;
            if([d openRFCOMMChannelSync:&channel withChannelID:cid delegate:link]!=kIOReturnSuccess || !channel) continue;
            link.channel=channel;
            return (__bridge_retained void *)link;
        }
    }
    return NULL;
}
int blud_read(void *ptr,unsigned char *dst,size_t n){
    @autoreleasepool{
        BludLink *link=(__bridge BludLink *)ptr;
        NSDate *end=[NSDate dateWithTimeIntervalSinceNow:1.5];
        while(!link.closed && !link.pending.length){
            if([end timeIntervalSinceNow]<=0)return -1;
            [[NSRunLoop currentRunLoop] runMode:NSDefaultRunLoopMode beforeDate:end];
        }
        if(link.closed)return 0;
        NSUInteger len=MIN(n,link.pending.length);
        [link.pending getBytes:dst length:len];
        [link.pending replaceBytesInRange:NSMakeRange(0,len) withBytes:NULL length:0];
        return (int)len;
    }
}
int blud_write(void *ptr,const unsigned char *src,uint16_t n){
    @autoreleasepool{
        BludLink *link=(__bridge BludLink *)ptr;
        return !link.closed && [link.channel writeSync:(void *)src length:n]==kIOReturnSuccess;
    }
}
void blud_close(void *ptr){
    @autoreleasepool{
        BludLink *link=(__bridge_transfer BludLink *)ptr;
        [link.channel setDelegate:nil];
        [link.channel closeChannel];
    }
}
