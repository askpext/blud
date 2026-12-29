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
            if(name && identifier(d))found(ctx,identifier(d),name.UTF8String,([d isConnected]?1:0) | (([d classOfDevice] & 0x1f00)==0x0400?2:0));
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

// system_profiler only exposes a single level for some headsets. Match on
// the address inside the connected section, never the user-editable alias.
int blud_battery(uint64_t addr){
    @autoreleasepool{
        NSTask *task=[NSTask new];
        task.executableURL=[NSURL fileURLWithPath:@"/usr/sbin/system_profiler"];
        task.arguments=@[@"SPBluetoothDataType",@"-json",@"-timeout",@"5"];
        NSPipe *pipe=[NSPipe pipe];
        task.standardOutput=pipe;
        if(![task launchAndReturnError:nil])return -1;
        NSData *data=[pipe.fileHandleForReading readDataToEndOfFile];
        [task waitUntilExit];
        if(task.terminationStatus!=0)return -1;
        NSDictionary *root=[NSJSONSerialization JSONObjectWithData:data options:0 error:nil];
        if(![root isKindOfClass:[NSDictionary class]])return -1;
        NSString *expected=[NSString stringWithFormat:@"%012llX",(unsigned long long)addr];
        for(NSDictionary *controller in root[@"SPBluetoothDataType"]){
            if(![controller isKindOfClass:[NSDictionary class]])continue;
            for(NSDictionary *entry in controller[@"device_connected"]){
                if(![entry isKindOfClass:[NSDictionary class]])continue;
                for(NSDictionary *d in entry.allValues){
                    if(![d isKindOfClass:[NSDictionary class]])continue;
                    NSString *raw=d[@"device_address"];
                    if(![raw isKindOfClass:[NSString class]])continue;
                    NSString *key=[[raw.uppercaseString stringByReplacingOccurrencesOfString:@":" withString:@""] stringByReplacingOccurrencesOfString:@"-" withString:@""];
                    if(![key isEqualToString:expected])continue;
                    NSString *text=[d[@"device_batteryLevelMain"] description];
                    if(!text)continue;
                    NSScanner *scanner=[NSScanner scannerWithString:text];
                    int level=-1;
                    if([scanner scanInt:&level] && level>=0 && level<=100)return level;
                }
            }
        }
        return -1;
    }
}
int blud_model_ids(uint64_t addr, unsigned *vendor, unsigned *product) {
    @autoreleasepool {
        for(IOBluetoothDevice *d in [IOBluetoothDevice pairedDevices]){
            if(identifier(d)!=addr)continue;
            IOBluetoothSDPServiceRecord *record=[d getServiceRecordForUUID:[IOBluetoothSDPUUID uuid16:0x1200]];
            if(!record)continue;
            NSNumber *v=[[record getAttributeDataElement:0x0201] getNumberValue];
            NSNumber *p=[[record getAttributeDataElement:0x0202] getNumberValue];
            if(!v || !p)return 0;
            *vendor=v.unsignedShortValue;
            *product=p.unsignedShortValue;
            return 1;
        }
        return 0;
    }
}
