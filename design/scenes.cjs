// Original, deterministic SVG scenery. Run with Node from the project root.
const { writeFileSync }=require('node:fs');
const scenes=[
 ['fjord',['#081524','#10304a','#226181','#55c3bd','#ffc58e','#ffeed0','#5193a3','#256281','#103d59','#0a293e','#061727'],1320,245],
 ['amber',['#302346','#653861','#bb6679','#ff9b77','#ffd597','#fff1cc','#c57877','#914c61','#663553','#3b243e','#21192d'],300,315],
 ['mist',['#213d4f','#427574','#66a196','#bbd4b4','#fbe6b4','#fff6c8','#70a596','#42827f','#2f616d','#1a4553','#102b39'],1245,250],
 ['iris',['#100e32','#382457','#624aad','#a394ef','#fcabcf','#fff4f1','#9774bf','#6448a9','#382a86','#241c58','#130f38'],380,220]
];
let seed=1848;
const r=()=> (seed=seed*16807%2147483647)/2147483647;
const n=x=>Math.round(x);
function grad(id,colors){
 return '<linearGradient id="'+id+'" x2="0" y2="1">'+colors.map((c,i)=>'<stop offset="'+i/(colors.length-1)+'" stop-color="'+c+'"/>').join('')+'</linearGradient>';
}
function path(d,fill,o=1){return '<path fill="'+fill+'" opacity="'+o+'" d="'+d+'"/>'}
function mountain(x,y,end,lim,roughness,coords){
 if(Math.abs(end-x)<5){coords.push([x,y]);return;}
 const mid=(end+x)/2,h=(lim+y)/2+(r()-.5)*roughness;
 mountain(x,y,mid,h,roughness*.565,coords); mountain(mid,h,end,lim,roughness*.565,coords);
}
function range(points,roughness,color,trees=false){
 const coords=[];for(let i=1;i<points.length;i++) mountain(...points[i-1],...points[i],roughness,coords);
 coords.push(points.at(-1));
 const bank=points.at(-1)[1]<800 && trees;
 const shore=bank?(points[0][0]>800?'L1100 741 1087 749 1190 756 1160 768 1570 923 1610 940':'L561 738 576 745 485 758 524 767 427 803 280 861 21 947 -10 970'):'';
 let d=path('M'+coords.map(([a,b])=>n(a)+' '+n(b)).join('L')+shore+'V1020H'+(points[0][0]>800?1610:-10)+'Z',color);
 if(trees) {
  let woods='';
  for(const [x,y] of coords){
    if(r()<.23 || (bank && y>729))continue;const h=(14+60*r())*Math.min(1,Math.abs(x-865)/710)*(bank?Math.min(1,(734-y)/47):1),w=h*.2;
    const f=(a,b)=>n(x+a*w)+' '+n(y-b*h);
    woods+='M'+f(0,1)+'L'+f(.49,.61)+' '+f(.21,.65)+' '+f(.76,.32)+' '+f(.4,.39)+' '+f(1,.03)+' '+f(.12,.1)+' '+f(.1,-.17)+' '+f(-.13,-.17)+' '+f(-.14,.1)+' '+f(-.89,.04)+' '+f(-.4,.36)+' '+f(-.72,.29)+' '+f(-.22,.65)+' '+f(-.48,.6)+'Z';
  } d+=path(woods,color)
 }
 return d;
}
for(const [name,c,sx,sy] of scenes) {
 let out='<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 950" preserveAspectRatio="xMidYMid slice"><defs>'+grad('sky',c.slice(0,5))+grad('lake',[c[4],c[6],c[7],c[9]])+'<radialGradient id="glow"><stop stop-color="'+c[5]+'" stop-opacity=".43"/><stop offset="1" stop-color="'+c[5]+'" stop-opacity="0"/></radialGradient>'+grad('veil',[c[0],c[1]])+'<filter id="cloud"><feGaussianBlur stdDeviation="22"/></filter></defs>';
 out+='<rect width="1600" height="715" fill="url(#sky)"/>';
 for(let i=0;i<255;i++){
  const x=n(r()*1600),y=n(r()**1.45*535),o=n(r()*8)/10,sz=n((.4+r()**4*1.6)*10)/10;
  out+='<circle cx="'+x+'" cy="'+y+'" r="'+sz+'" opacity="'+o+'" fill="#fff"/>';
  if(sz>1.68)out+=path('M'+(x-5)+' '+y+'l4 -1 1 -5 1 5 5 1 -5 1 -1 5 -1 -5Z','#fff',o);
 }
 if(name==='fjord'||name==='iris'){
  out+='<g filter="url(#cloud)">';
  out+=path('M-100 560 Q100 360 420 291 T830 26 Q695 322 430 331 T-100 730Z',c[3],.32);
  out+=path('M-100 543 Q80 300 385 290 T735 -60 Q637 262 366 270 T-100 362Z',c[3],.16);
  out+=path('M865 -32 Q933 194 1675 330 L1673 450 Q960 216 865 -32',c[3],.19)+'</g>';
 }
 out+='<circle cx="'+sx+'" cy="'+sy+'" r="260" fill="url(#glow)"/><circle cx="'+sx+'" cy="'+sy+'" r="'+(name==='amber'?93:51)+'" fill="'+c[5]+'"/>';
 for(let i=0;i<22;i++){
  const x=n(r()*1760-180),y=n(340+r()*250),l=n(80+350*r());
  out+=path('M'+x+' '+y+'q'+n(l*.65)+' '+n(-r()*23)+' '+l+' -4Z',c[5],.16);
 }
 out+=range([[-5,375],[205,508],[306,459],[540,632],[690,612],[820,665],[952,619],[1040,647],[1199,554],[1307,581],[1435,475],[1605,408]],79,c[6]);
 out+=range([[-5,427],[140,522],[239,490],[510,625],[602,598],[786,689],[889,681],[1077,637],[1298,497],[1362,514],[1520,363],[1605,386]],66,c[7]);
 out+=range([[-5,438],[115,460],[320,587],[534,595],[683,671],[880,708],[1033,697],[1275,615],[1412,524],[1605,476]],52,c[8]);
 out+='<rect y="700" width="1600" height="250" fill="url(#lake)"/>';
 for(let i=0;i<410;i++){
  const x=n(r()*1600),y=n(701+r()**1.63*254),w=n(8+r()**2*124);
  out+=path('M'+x+' '+y+'l'+w+' -1 -'+n(w*.8)+' 2Z',r()<.47?c[9]:c[5],.28);
 }
 out+=range([[-5,494],[91,548],[199,545],[380,662],[611,706],[633,732]],44,c[9],true);
 out+=range([[1605,451],[1470,594],[1342,644],[1236,687],[1059,701],[984,733]],38,c[9],true);
 // Foreground, cut to independent left and right banks.
 out+=range([[-5,595],[121,654],[268,733],[413,755],[565,798],[682,811],[805,824],[754,834],[420,877],[290,950]],35,c[10],true);
 out+=range([[1605,567],[1465,615],[1351,687],[1277,749],[1093,767],[990,802],[1375,881],[1450,950]],30,c[10],true);
 out+='</svg>';writeFileSync('ui/'+name+'.svg',out);
}
