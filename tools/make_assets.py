#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif with PIL (dark UI mock)."""
import os
from PIL import Image, ImageDraw, ImageFont
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
ACCENT="#a78bfa"; ACCENT2="#e879f9"; MOTIF="vinyl"; TITLE="Music Rights Notebook"; N="1567"
def hx(c): return tuple(int(c[i:i+2],16) for i in (1,3,5))
def font(size,bold=False):
    for p in ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]:
        if os.path.exists(p): return ImageFont.truetype(p,size)
    return ImageFont.load_default()
def motif(d,x,y,s,phase=0):
    a,b=hx(ACCENT),hx(ACCENT2)
    if MOTIF=="scale":
        d.line([x,y+40*s,x+260*s,y+22*s],fill=a,width=max(3,int(7*s)))
        d.line([x+130*s,y+18*s,x+130*s,y+140*s],fill=b,width=max(3,int(7*s)))
        d.arc([x+8*s,y+52*s,x+96*s,y+118*s],0,180,fill=a,width=max(3,int(6*s)))
        d.arc([x+168*s,y+34*s,x+256*s,y+100*s],0,180,fill=a,width=max(3,int(6*s)))
        d.rounded_rectangle([x+82*s,y+142*s,x+178*s,y+156*s],radius=6,fill=a)
    elif MOTIF=="frame":
        for i,(dx,dy,w,h,c) in enumerate([(0,24,120,150,a),(92,4,108,134,b),(176,44,88,110,a)]):
            d.rounded_rectangle([x+dx*s,y+dy*s,x+(dx+w)*s,y+(dy+h)*s],radius=6,outline=c,width=max(3,int(8*s)),fill=(255,255,255,18) if False else None)
        d.ellipse([x+128*s,y+38*s,x+158*s,y+68*s],fill=a)
        d.line([x+104*s,y+122*s,x+146*s,y+82*s,x+188*s,y+122*s],fill=a,width=max(3,int(6*s)))
    elif MOTIF=="vinyl":
        cx,cy,r=x+92*s,y+86*s,82*s
        for rr,c in [(r,a),(r*.78,(57,65,90)),(r*.58,(57,65,90)),(r*.34,a)]:
            d.ellipse([cx-rr,cy-rr,cx+rr,cy+rr],fill=(23,27,36) if rr>r*.4 else c,outline=c,width=3)
        d.ellipse([cx-6*s,cy-6*s,cx+6*s,cy+6*s],fill=(11,15,23))
        d.line([x+252*s,y+14*s,cx+18*s,cy-8*s],fill=b,width=max(3,int(7*s)))
    elif MOTIF=="book":
        heights=[150,124,166,112,140]; cols=[a,b,(232,220,192),a,b]
        for i,(h,c) in enumerate(zip(heights,cols)):
            d.rounded_rectangle([x+i*54*s,y+(172-h)*s,x+(i*54+42)*s,y+172*s],radius=6,fill=c)
        d.rounded_rectangle([x-6*s,y+172*s,x+272*s,y+184*s],radius=4,fill=a)
    else:
        for i,c in enumerate([a,b,a]):
            d.rounded_rectangle([x+i*92*s,y+8*s,x+(i*92+80)*s,y+172*s],radius=14,outline=c,width=3,fill=(22,28,40))
            for j in range(2+(i==1)):
                d.rounded_rectangle([x+(i*92+12)*s,y+(24+j*44)*s,x+(i*92+68)*s,y+(52+j*44)*s],radius=8,fill=c if j%2==0 else b)
def frame(w=1200,h=760,phase=0):
    img=Image.new("RGB",(w,h),(11,15,23)); d=ImageDraw.Draw(img); a,b=hx(ACCENT),hx(ACCENT2)
    for i in range(220):
        t=i/220; d.line([w-420+i*2,0,w-420+i*2,300],fill=(int(11+40*t),int(15+30*t),int(23+45*t)))
    d.rounded_rectangle([48,40,330,82],radius=21,outline=a,width=2,fill=(22,28,40))
    d.text((70,52),"ARA "+N+" · LOCAL ONLY",font=font(19,True),fill=a)
    for i,lab in enumerate(["EN","PT","ES"]):
        x=w-300+i*84; d.rounded_rectangle([x,40,x+68,82],radius=21,fill=a if i==0 else (22,28,40),outline=a,width=2)
        d.text((x+18,52),lab,font=font(19,True),fill=(16,19,26) if i==0 else (167,178,194))
    d.text((48,112),TITLE,font=font(52,True),fill=(242,245,249))
    d.text((50,178),"Trilingual EN / PT / ES · 127.0.0.1",font=font(24),fill=(167,178,194))
    motif(d,w-430,120,1.35,phase)
    stats=[("6","items"),("72.5","avg score"),("4","flagged")]
    for i,(v,lab) in enumerate(stats):
        x=48+i*250; d.rounded_rectangle([x,300,x+224,430],radius=22,fill=(22,28,40),outline=(52,62,82),width=2)
        d.text((x+24,322),v,font=font(58,True),fill=a); d.text((x+24,392),lab,font=font(21),fill=(167,178,194))
    for i in range(3):
        x=48+i*372; y=470+((i%2)*16)
        d.rounded_rectangle([x,y,x+344,y+220],radius=22,fill=(22,28,40),outline=(52,62,82),width=2)
        d.rounded_rectangle([x+22,y+22,x+150,y+54],radius=16,fill=a)
        d.text((x+22,y+72),str([15, 50, 85][i]),font=font(54,True),fill=a)
        bw=int(300*([15, 50, 85][i]/100)*(0.55+0.45*((phase+i)%6)/5)) if phase else int(300*([15, 50, 85][i]/100))
        d.rounded_rectangle([x+22,y+150,x+322,y+166],radius=8,fill=(40,48,66))
        d.rounded_rectangle([x+22,y+150,x+22+bw,y+166],radius=8,fill=b)
        d.text((x+22,y+182),"score / 100",font=font(19),fill=(167,178,194))
    return img
def main():
    os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
    frame().save(os.path.join(ROOT,"assets","print.png"))
    frames=[frame(1200,760,p).resize((900,570)) for p in range(12)]
    frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=180,loop=0)
    print("wrote assets/print.png assets/demo.gif")
if __name__=="__main__": main()
