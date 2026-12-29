// Pixel equalizer over water. Run with Node 22+.
import { deflateSync, crc32 } from 'node:zlib';
import { writeFileSync } from 'node:fs';
const save=(name,bytes)=>writeFileSync(new URL(name,import.meta.url),bytes);
function chunk(name,bytes){
 const data=Buffer.concat([Buffer.from(name),bytes]),header=Buffer.alloc(4),checksum=Buffer.alloc(4);
 header.writeUInt32BE(bytes.length);checksum.writeUInt32BE(crc32(data));return Buffer.concat([header,data,checksum]);
}
function png(n){
 const buf=Buffer.alloc((4*n+1)*n);
 for(let j=0;j<n;j++)for(let i=0;i<n;i++){
  const u=(i+.5)*32/n,v=(j+.5)*32/n;
  if(Math.hypot(Math.max(0,Math.abs(u-16)-8),Math.max(0,Math.abs(v-16)-8))>7.8)continue;
  const x=Math.floor(u),y=Math.floor(v);
  let c=0x0c3142ff;
  if(y<20)c=0x156d99ff;
  if(y===19&&x%7!==0)c=0x3498b4ff;
  for(let k=0;k<5;k++){
   const h=[6,10,14,8,11][k];
   if(x>=5+k*5&&x<8+k*5){
    if(y<19&&y>=19-h)c=0xfff3ccff;
    if(y>=21&&y<21+h/2&&y!==24)c=y<24?0x84d5d6ff:0x359abcff;
   }
  }
  buf.writeUInt32BE(c,j*(4*n+1)+1+i*4);
 }
 const header=Buffer.alloc(13);header.writeUInt32BE(n);header.writeUInt32BE(n,4);header[8]=8;header[9]=6;
 return Buffer.concat([Buffer.from('89504e470d0a1a0a','hex'),chunk('IHDR',header),chunk('IDAT',deflateSync(buf)),chunk('IEND',Buffer.alloc(0))]);
}
const sizes=[16,24,32,48,64,128,256],imgs=sizes.map(png);
const ico=Buffer.alloc(6+16*sizes.length);
ico[2]=1;ico[4]=sizes.length;
let pos=ico.length;
for(const [i,n] of sizes.entries()){
 const off=6+16*i;ico[off]=ico[off+1]=n%256;ico[off+4]=1;ico[off+6]=32;
 ico.writeUInt32LE(imgs[i].length,off+8);ico.writeUInt32LE(pos,off+12);pos+=imgs[i].length;
}
save('blud.ico',Buffer.concat([ico,...imgs]));
save('blud.png',png(256));
const blocks=[];
for(const [key,size] of Object.entries({icp4:16,icp5:32,icp6:64,ic07:128,ic08:256,ic09:512,ic10:1024,ic11:32,ic12:64,ic13:256,ic14:512})){
 const block=Buffer.concat([Buffer.from(key),Buffer.alloc(4),png(size)]);block.writeUInt32BE(block.length,4);blocks.push(block)
}
const icns=Buffer.concat([Buffer.from('icns'),Buffer.alloc(4),...blocks]);icns.writeUInt32BE(icns.length,4);save('blud.icns',icns);
