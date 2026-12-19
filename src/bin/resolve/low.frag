#version 100
precision mediump float;
varying highp vec2 uv;
uniform sampler2D Texture;
uniform highp vec2 pixel;
float lightness(vec3 v) { return dot(v,vec3(.2126,.7152,.0722)); }
void main() {
    vec4 base=texture2D(Texture,uv);
    vec3 north=texture2D(Texture,uv+vec2(0.,pixel.y)).rgb;
    vec3 south=texture2D(Texture,uv-vec2(0.,pixel.y)).rgb;
    vec3 east =texture2D(Texture,uv+vec2(pixel.x,0.)).rgb;
    vec3 west =texture2D(Texture,uv-vec2(pixel.x,0.)).rgb;
    vec3 lo=min(base.rgb,min(min(north,south),min(east,west)));
    vec3 hi=max(base.rgb,max(max(north,south),max(east,west)));
    float c=lightness(base.rgb);
    float n=lightness(north), s=lightness(south), e=lightness(east), w=lightness(west);
    float hi_l=max(c,max(max(n,s),max(e,w)));
    float lo_l=min(c,min(min(n,s),min(e,w)));
    float contrast=hi_l-lo_l;
    // Favour the axis normal to a one-sided step. An isolated thin
    // detail or two crossing edges stay crisp instead of being averaged away.
    float dx=abs(e-w), dy=abs(n-s);
    bool vertical=dx>=dy;
    float slope=vertical?dx:dy;
    float cross_slope=vertical?dy:dx;
    float other=vertical?max(abs(n-c),abs(s-c)):max(abs(e-c),abs(w-c));
    float anisotropy=smoothstep(.018,.11,slope-cross_slope);
    float step_edge=smoothstep(.10,.32,contrast)*anisotropy*
        (1.-smoothstep(.036,.14,other));
    vec3 horizontal_pair=(east+west)*.5;
    vec3 vertical_pair=(north+south)*.5;
    vec3 edge_target=vertical?horizontal_pair:vertical_pair;
    // Reuse the same five reads for antialiasing a roofline and recovering
    // moderate cloth, bark and stone texture; there is no additional pass.
    vec3 center=mix(base.rgb,edge_target,.33*step_edge);
    float gain=.40*smoothstep(.014,.070,contrast)*(1.-smoothstep(.17,.37,contrast));
    vec3 unsharp=base.rgb-(horizontal_pair+vertical_pair)*.5;
    vec3 enhanced=clamp(center+clamp(unsharp*gain,-.028,.028),lo,hi);
    gl_FragColor=vec4(enhanced,base.a);
}
