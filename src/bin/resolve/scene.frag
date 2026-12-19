#version 100
precision highp float;
varying highp vec2 uv;
uniform sampler2D Texture;
uniform highp sampler2D SceneDepth;
uniform vec2 pixel;
uniform vec2 depth_range;
uniform vec2 project_scale;
uniform vec3 mode;

float luma(vec3 rgb) { return dot(rgb,vec3(.2126,.7152,.0722)); }
float eye_depth(float raw) {
    return depth_range.x*depth_range.y /
           (depth_range.y-raw*(depth_range.y-depth_range.x));
}
float paired_contact(vec2 offset,float depth,float radius,float bias) {
    vec2 a=uv-offset;
    vec2 b=uv+offset;
    if(any(lessThan(a,vec2(0.))) || any(greaterThan(a,vec2(1.))) ||
       any(lessThan(b,vec2(0.))) || any(greaterThan(b,vec2(1.)))) return 0.;
    float z1=texture2D(SceneDepth,a).r, z2=texture2D(SceneDepth,b).r;
    // Projected depth varies linearly over a planar surface. Take the mean
    // in projected space *before* linearizing it, so a sloped roof or road
    // contributes no false self-occlusion even at shallow camera angles.
    float crease=depth-eye_depth((z1+z2)*.5);
    float thickness=max(abs(eye_depth(z1)-depth),abs(eye_depth(z2)-depth));
    float locality=1.-smoothstep(radius*.44,radius*1.45,thickness);
    return smoothstep(bias,bias+radius*.29,crease)*locality;
}
float contact_shadow() {
    float raw=texture2D(SceneDepth,uv).r;
    if(raw>=.99990) return 0.;
    float depth=eye_depth(raw);
    if(depth>560.) return 0.;
    float radius=mix(4.7,9.0,smoothstep(60.,245.,depth));
    float uv_radius=clamp(radius/(2.*project_scale.y*depth),pixel.y*2.,pixel.y*25.);
    vec2 span=vec2(uv_radius*project_scale.y/project_scale.x,uv_radius);
    // Ignore projected depth quantization (the low end is 16-bit depth).
    // Center gradients alone are not a reliable normal on these buffers.
    float bias=.10+1.9*depth*depth/(65535.*depth_range.x);
    float occ=paired_contact(span*vec2( .84, .16),depth,radius,bias);
    occ+=paired_contact(span*vec2(-.18, .83),depth,radius,bias);
    occ+=paired_contact(span*vec2( .40, .44),depth,radius,bias);
    occ+=paired_contact(span*vec2(-.39, .42),depth,radius,bias);
    return min(.28,occ*.125)*(1.-smoothstep(240.,560.,depth));
}
vec3 edge_color(vec3 center) {
    float la=luma(texture2D(Texture,uv+pixel*vec2(-1.,-1.)).rgb);
    float lb=luma(texture2D(Texture,uv+pixel*vec2( 1.,-1.)).rgb);
    float lc=luma(texture2D(Texture,uv+pixel*vec2(-1., 1.)).rgb);
    float ld=luma(texture2D(Texture,uv+pixel*vec2( 1., 1.)).rgb);
    float lm=luma(center);
    float hi=max(lm,max(max(la,lb),max(lc,ld)));
    float lo=min(lm,min(min(la,lb),min(lc,ld)));
    if(hi-lo<max(.039,hi*.119)) return center;
    vec2 edge=vec2((lc+ld)-(la+lb),(la+lc)-(lb+ld));
    float scale=1./(min(abs(edge.x),abs(edge.y))+.028+(la+lb+lc+ld)*.012);
    edge=clamp(edge*scale,vec2(-4.),vec2(4.))*pixel;
    vec3 narrow=.5*(texture2D(Texture,uv-edge*.167).rgb+texture2D(Texture,uv+edge*.167).rgb);
    vec3 wide=.5*narrow+.25*(texture2D(Texture,uv-edge*.46).rgb+texture2D(Texture,uv+edge*.46).rgb);
    float n=luma(wide);
    return mix(center,(n<lo || n>hi)?narrow:wide,.74);
}
// Integrate a rotated footprint in the already supersampled scene. Hard
// silhouettes use a wider footprint; flat textured surfaces keep their
// centre sample. No sharpening halo, new pass, or UI filtering.
vec3 cinema_color(vec3 center) {
    vec2 a=vec2(.51,.24)*pixel;
    vec2 b=vec2(-.24,.51)*pixel;
    vec3 c0=texture2D(Texture,uv+a).rgb;
    vec3 c1=texture2D(Texture,uv-a).rgb;
    vec3 c2=texture2D(Texture,uv+b).rgb;
    vec3 c3=texture2D(Texture,uv-b).rgb;
    float lo=min(luma(center), min(min(luma(c0),luma(c1)),min(luma(c2),luma(c3))));
    float hi=max(luma(center), max(max(luma(c0),luma(c1)),max(luma(c2),luma(c3))));
    float mix_area=.42+.47*smoothstep(.058,.30,hi-lo);
    // A cheap linear-light footprint (gamma 2 approximation). Averaging
    // display values would leave dark fringes on thin roof edges against
    // the sky. Native resolution overlays are drawn after this pass.
    vec3 energy=(c0*c0+c1*c1+c2*c2+c3*c3)*.25;
    return sqrt(max(vec3(0.),mix(center*center,energy,mix_area)));
}
void main() {
    vec4 original=texture2D(Texture,uv);
    vec3 resolved=mode.x>1.5?cinema_color(original.rgb):
        (mode.x>.5?edge_color(original.rgb):original.rgb);
    float occlusion=mode.y>.5?contact_shadow():0.;
    // Resolve operates after tonemapping. Multiply lightly rather than
    // treating the already-compressed highlight as direct illumination.
    if(mode.z>.5) {
        gl_FragColor=vec4(vec3(1.-occlusion*2.35),1.);
        return;
    }
    gl_FragColor=vec4(resolved*(1.-occlusion),original.a);
}
