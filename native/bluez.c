#include <bluetooth/bluetooth.h>
#include <bluetooth/rfcomm.h>
#include <bluetooth/sdp.h>
#include <bluetooth/sdp_lib.h>
#include <unistd.h>
#include <sys/socket.h>

// Resolve the advertised RFCOMM channel, which varies by firmware.
int blud_open(uint64_t address, const unsigned char *service) {
    bdaddr_t dest;
    for(int i=0;i<6;i++) dest.b[i]=(address>>(8*i))&255;
    sdp_session_t *session=sdp_connect(BDADDR_ANY,&dest,SDP_RETRY_IF_BUSY);
    if(!session) return -1;
    uuid_t uuid;
    sdp_uuid128_create(&uuid,service);
    uint32_t range=0x0000ffff;
    sdp_list_t *search=sdp_list_append(NULL,&uuid), *attrs=sdp_list_append(NULL,&range), *records=NULL;
    int channel=0;
    if(sdp_service_search_attr_req(session,search,SDP_ATTR_REQ_RANGE,attrs,&records)==0){
        for(sdp_list_t *node=records;node;node=node->next){
            sdp_list_t *protocols=NULL;
            if(channel<=0 && sdp_get_access_protos(node->data,&protocols)==0){
                channel=sdp_get_proto_port(protocols,RFCOMM_UUID);
                for(sdp_list_t *l=protocols;l;l=l->next) sdp_list_free(l->data,NULL);
                sdp_list_free(protocols,NULL);
            }
            sdp_record_free(node->data);
        }
    }
    sdp_list_free(records,NULL);
    sdp_list_free(search,NULL);
    sdp_list_free(attrs,NULL);
    sdp_close(session);
    if(channel<=0||channel>30)return -1;
    struct sockaddr_rc target={.rc_family=AF_BLUETOOTH,.rc_bdaddr=dest,.rc_channel=channel};
    int fd=socket(AF_BLUETOOTH,SOCK_STREAM|SOCK_CLOEXEC,BTPROTO_RFCOMM);
    if(fd<0)return -1;
    if(connect(fd,(struct sockaddr*)&target,sizeof target)<0){close(fd);return -1;}
    return fd;
}
