#include <metal_stdlib>
using namespace metal;
using Image = texture2d<float>;
constexpr sampler sampleInk(filter::linear, mip_filter::linear, address::clamp_to_edge);
float ease(float start,float end,float frame) {
    float x=saturate((frame-start)/(end-start));
    return x*x*x*(10.+x*(-15.+6.*x));
}
float distanceToWindow(float2 p) {
    float2 q=abs(p)-float2(.85,.5)+corner;
    return min(max(q.x,q.y),0.)+length(max(q,0.))-corner;
}
float3 caption(float3 color, Image words, float2 point, int row, float weight) {
    float2 uv=(point+float2(.791,.155-.025*(1.-weight)))/float2(.761,.338);
    if(any(uv<0.) || any(uv>1.)) return color;
    float alpha=words.sample(sampleInk,float2(uv.x,(uv.y+row)/8.),level(0.)).r;
    return mix(color,ink,alpha*weight);
}
kernel void expose(Image film [[texture(0)]],Image canvas [[texture(1)]],Image logo [[texture(2)]],Image words [[texture(3)]],
    device uchar4 *out [[buffer(0)]],constant uint4 &s [[buffer(1)]],uint2 gid [[thread_position_in_grid]]) {
    bool compare = s.w == 1;
    float f=s.z;
    if(compare) {
        f=f<165. ? f : f<428. ? mix(165.,350.,(f-165.)/263.) : f<719. ? mix(350.,516.,(f-428.)/291.) : mix(516.,890.,(f-719.)/172.);
    }
    float2 p=(float2(gid)+.5-.5*float2(s.xy))/float(s.y);
    float account=ease(69.,176.,f);
    float close=ease(318.,412.,f);
    float open=compare ? ease(549.,814.,f) : ease(525.,627.,f);
    float finish=compare ? open : ease(717.,829.,f);
    float dusk=close-open;
    float2 uv=.5+p*float2(.474,.739)+float2(-.034+.069*account+.038*close-.1*finish,-.098+.045*dusk-.001*finish);
    uv+=float2(.014,-.012)*sin(.0035*f+uv.y*3.);
    float3 oil=canvas.sample(sampleInk,uv,level(.25)).rgb;
    float pigment=smoothstep(.19,.86,oil.r);
    float3 color=mix(oil,oil*float3(.858,.987,1.075)+float3(.071,.017,.032),account);
    color=mix(color,oil*float3(1.1,.83,.91)+float3(.03,.055,.055),dusk);
    color=mix(color,oil*float3(1.05,1.,.96),finish);
    color+=float3(.11,.084,.058)*pigment*exp(-4.*length(p+float2(.57,0.)));
    float travel=ease(66.,116.,f)-ease(116.,188.,f);
    float size=.544+.069*account+.515*close+.986*open-1.548*finish+.232*travel;
    float angle=-.305+.376*account-.272*close+.369*open-.168*finish;
    float tilt=.074-.108*account+.12*close-.126*open+.04*finish;
    float2 anchor=float2(-.17-.045*account+.021*close+.009*open-.019*finish-.516*travel,.014+.093*close+.784*open-.89*finish);
    float3 origin=float3(anchor,2.7);
    float3 right=float3(cos(angle),0.,sin(angle));
    float3 down=float3(-sin(tilt)*sin(angle),cos(tilt),sin(tilt)*cos(angle));
    float3 normal=cross(right,down);
    float3 ray=float3(p,2.7);
    float3 hit=ray*(dot(origin,normal)/dot(ray,normal))-origin;
    float2 local=float2(dot(hit,right),dot(hit,down))/size-float2(.85,0.);
    float dist=distanceToWindow(local);
    float shadow=distanceToWindow(local-float2(.013,.061));
    color*=1.-.27*exp(-max(shadow,0.)*15.)-.12*exp(-max(dist,0.)*65.);
    float2 st=.5+local/float2(1.7,1.);
    float lod=max(0.,log2(1600./(float(s.y)*size)));
    float3 page=film.sample(sampleInk,st,level(lod+4.3*dusk*smoothstep(.10,.32,.10-p.y)+3.85*dusk*smoothstep(.2,.44,abs(p.y-.09)) + 3.5*(open-finish)*smoothstep(.14,.41,abs(p.y-.03)))).rgb;
    float aa=1./(size*s.y);
    color=mix(color,page,1.-smoothstep(-aa,aa,dist));
    color=caption(color,words,p,0,1.-ease(62.,92.,f)+ease(771.,829.,f));
    if(compare) {
        color=caption(color,words,p,s.z<238 ? 4 : 5,ease(143.,176.,f)-ease(328.,354.,f));
        color=caption(color,words,p,s.z<591 ? 6 : 7,ease(365.,396.,f)-ease(527.,587.,f));
    } else {
        color=caption(color,words,p,1,ease(160.,188.,f)-ease(318.,358.,f));
        color=caption(color,words,p,2,ease(358.,405.,f)-ease(519.,562.,f));
        color=caption(color,words,p,3,ease(565.,610.,f)-ease(707.,746.,f));
    }
    float2 markUV=(p+float2(.781,.277))/.099;
    if(all(markUV>0.) && all(markUV<1.)) {
        float4 mark=logo.sample(sampleInk,markUV,level(1.8));
        color=mix(color,mark.rgb,mark.a*(1.-ease(62.,92.,f)+ease(771.,829.,f)));
    }
    out[gid.y*s.x+gid.x]=uchar4(uchar3(saturate(color.bgr)*255.+.5),255);
}
