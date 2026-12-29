#include <windows.h>
#include <setupapi.h>
#include <devpropdef.h>
#include <stdint.h>
#include <wchar.h>

// Read only the HFP node for this Bluetooth address. Names are not unique.
int blud_battery(uint64_t addr) {
    static const DEVPROPKEY battery = {
        {0x104ea319,0x6ee2,0x4701,{0xbd,0x47,0x8d,0xdb,0xf4,0x25,0xbb,0xe5}},2
    };
    HDEVINFO set=SetupDiGetClassDevsW(NULL,L"BTHENUM",NULL,DIGCF_PRESENT|DIGCF_ALLCLASSES);
    if(set==INVALID_HANDLE_VALUE)return -1;
    WCHAR token[32];
    swprintf_s(token,32,L"&%012llX_", (unsigned long long)addr);
    SP_DEVINFO_DATA dev={0};
    dev.cbSize=sizeof(dev);
    int level=-1;
    for(DWORD i=0; SetupDiEnumDeviceInfo(set,i,&dev);i++){
        WCHAR path[512];
        if(!SetupDiGetDeviceInstanceIdW(set,&dev,path,512,NULL))continue;
        CharUpperBuffW(path,(DWORD)wcslen(path));
        if(!wcsstr(path,L"{0000111E-") || !wcsstr(path,token))continue;
        DEVPROPTYPE type=0;
        BYTE value=0;
        if(SetupDiGetDevicePropertyW(set,&dev,&battery,&type,&value,1,NULL,0) &&
           type==DEVPROP_TYPE_BYTE && value<=100){
            level=value;
            break;
        }
    }
    SetupDiDestroyDeviceInfoList(set);
    return level;
}
// The hardware model portion is shared across devices. Never return an
// instance ID, Bluetooth address or other per-unit identifier.
int blud_model_ids(uint64_t addr, unsigned *vendor, unsigned *product) {
    HDEVINFO set=SetupDiGetClassDevsW(NULL,L"BTHENUM",NULL,DIGCF_PRESENT|DIGCF_ALLCLASSES);
    if(set==INVALID_HANDLE_VALUE)return 0;
    WCHAR token[32];
    swprintf_s(token,32,L"&%012llX_", (unsigned long long)addr);
    SP_DEVINFO_DATA dev={0};
    dev.cbSize=sizeof(dev);
    int ok=0;
    for(DWORD i=0; SetupDiEnumDeviceInfo(set,i,&dev);i++){
        WCHAR path[512];
        if(!SetupDiGetDeviceInstanceIdW(set,&dev,path,512,NULL))continue;
        CharUpperBuffW(path,(DWORD)wcslen(path));
        if(!wcsstr(path,token))continue;
        WCHAR *vid=wcsstr(path,L"_VID&");
        if(vid && swscanf_s(vid,L"_VID&%8X_PID&%4X",vendor,product)==2){
            ok=1;
            break;
        }
    }
    SetupDiDestroyDeviceInfoList(set);
    return ok;
}
