// Regenerate with node assets/landscape.mjs (Node 22+).
import { deflateSync, crc32 } from 'node:zlib';
import { writeFileSync } from 'node:fs';
const W=216,H=150,scale=6;
const palette=['#0c3142','#0b4664','#0d5f88','#1779a7','#359abc','#72c8d0','#a9e0d6','#fff4cf','#e8ae64'].map(c=>Buffer.from(c.slice(1),'hex'));
const grid=new Uint8Array(W*H).fill(3);
let seed=31;
const rand=()=> (seed=seed*16807%2147483647)/2147483647;
function dot(x,y,c){x=Math.floor(x);y=Math.floor(y);if(x>=0&&x<W&&y>=0&&y<H)grid[y*W+x]=c}
function rect(x,y,w,h,c){for(let j=0;j<h;j++)for(let i=0;i<w;i++)dot(x+i,y+j,c)}
function line(x,y,X,Y,c){const n=Math.max(Math.abs(X-x),Math.abs(Y-y),1);for(let i=0;i<=n;i++)dot(x+(X-x)*i/n,y+(Y-y)*i/n,c)}
const dither=(x,y)=>[0,8,2,10,12,4,14,6,3,11,1,9,15,7,13,5][x%4+4*(y%4)]/16;
for(let y=0;y<102;y++)for(let x=0;x<W;x++){
 const a=Math.hypot(x-100,y-44);
 const glow=Math.max(0,(36-a)/35);
 const sky=3+Math.max(0,(y-42)/23)+glow*1.8;
 dot(x,y,a<12?7:Math.floor(sky+dither(x,y)));
}
function cloud(x,y,r){
 for(let i=0;i<8;i++){
 let a=x+(rand()-.5)*r*3,b=r*(.32+rand()*.6);
 for(let j=-b;j<=0;j++)for(let k=-b;k<b;k++)if(j*j+k*k<b*b)dot(a+k,y+j,j>-2&&rand()<.5?6:7);
 }
 for(let i=0;i<14;i++)rect(x+(rand()-.6)*r*4,y+rand()*4,rand()*11,1,6);
}
cloud(11,62,16);cloud(57,53,6);cloud(155,65,10);cloud(210,54,13);
function peak(x,y,w,h,col){
 for(let i=-w;i<w;i++){
 const edge=Math.floor(y+Math.abs(i)*h/w+Math.sin(i*.5)*1.1+rand()*2);
 for(let j=edge;j<103;j++){
 const ridge=x+Math.sin((j-y)*.36)*3-(j-y)*.18;
 const bright=x+i<ridge;
 let c=col+(bright?1:0);
 if(j<y+h*.31+Math.sin(i*.4)*3+rand()*3)c=bright?7:5;
 else if(rand()<.19&&j<edge+13)c++;
 if(j>91&&rand()<.3)c=4;
 dot(x+i,j,c)
 }
 }
}
peak(126,66,64,39,4);peak(48,69,50,34,3);peak(83,48,58,55,3);peak(65,69,37,39,2);
for(const [x,y] of [[122,49],[131,44],[139,50]]){
 line(x-3,y-1,x,y+1,1);line(x,y+1,x+3,y-2,1)
}
function pine(x,y,h,c){
 rect(x,y-h,1,h,c);
 for(let j=2;j<h-1;j++){
 let r=Math.ceil(j*.2*(1-(j%4)*.13));
 for(let i=-r;i<=r;i++)if(rand()>.13||i===0)dot(x+i,y-h+j+Math.abs(i)*.52,i<0&&rand()<.27?c+1:c);
 }
}
for(let i=0;i<W;i++) {
 let a=Math.abs(i-105)/100;
 let h=94-a*a*17+Math.sin(i*.12)*2+rand()*3;
 rect(i,h,1,102-h,2);
 if(rand()<.38)pine(i,99,100-h+rand()*6,2);
}
for(let i=0;i<86;i++){
 let x=rand()<.5?rand()*68:155+rand()*61;
 pine(x,100,6+Math.abs(x-110)*rand()*.24,1)
}
rect(0,99,216,3,1);rect(75,100,76,2,5);
// Cabin with a lit loft and two windows on the far shore.
rect(151,89,24,11,0);rect(153,89,8,10,7);rect(155,95,3,5,1);
for(let j=0;j<8;j++){rect(156-j,83+j,16+2*j,1,1);rect(156-j,83+j,1+2*j,1,7);dot(156-j,83+j,0)}
rect(155,88,3,3,1);rect(156,89,1,1,8);rect(167,82,2,4,0);
for(let x of [164,170]){rect(x,93,3,4,8);rect(x+1,93,1,4,7)}
for(let y=102;y<H;y++)for(let x=0;x<W;x++){
 const t=y-102;
 const xx=Math.max(0,Math.min(W-1,Math.floor(x+(rand()-.5)*(4+t*.55))));
 let c=grid[(100-Math.floor(t*.93))*W+xx];
 if(rand()<.25+t*.01)c=rand()<.55?3:4;
 if(Math.abs(x-100)<(3+t*.33)*rand())c=rand()<.74?7:5;
 dot(x,y,c);
}
for(let i=0;i<230;i++)rect(rand()*W,103+rand()*46,1+rand()*10,1,[2,4,5,6][i%4]);
for(let x=0;x<W;x++){
 let y=145-Math.pow(Math.abs(x-100)/110,2)*23+Math.sin(x*.12)*1.9-rand()*4;
 rect(x,y,1,H-y,0);
 for(let i=0;i<3;i++)line(x,y,x+rand()*4-2,y-rand()*7,0);
}
for(let [x,h] of [[3,44],[14,32],[25,16],[194,22],[208,46],[215,55]])pine(x,130,h,0);
const buf=Buffer.alloc((W*scale*3+1)*H*scale);
for(let y=0;y<H*scale;y++)for(let x=0;x<W*scale;x++)palette[grid[Math.floor(y/scale)*W+Math.floor(x/scale)]].copy(buf,y*(W*scale*3+1)+1+x*3);
function chunk(name,b){
 const a=Buffer.concat([Buffer.from(name),b]),h=Buffer.alloc(4),c=Buffer.alloc(4);
 h.writeUInt32BE(b.length);c.writeUInt32BE(crc32(a));return Buffer.concat([h,a,c])
}
let h=Buffer.alloc(13);h.writeUInt32BE(W*scale);h.writeUInt32BE(H*scale,4);h[8]=8;h[9]=2;
writeFileSync(new URL('lake.png',import.meta.url),Buffer.concat([Buffer.from('89504e470d0a1a0a','hex'),chunk('IHDR',h),chunk('IDAT',deflateSync(buf)),chunk('IEND',Buffer.alloc(0))]));
