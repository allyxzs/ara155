"""Gera print.png e demo.gif (PIL) refletindo a UI vinho/laranja do ARA 155."""
from pathlib import Path
from PIL import Image,ImageDraw,ImageFont
RAIZ=Path(__file__).resolve().parents[1]; A=RAIZ/"assets"; A.mkdir(exist_ok=True)
def fonte(n,bold=False):
    p="/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    try: return ImageFont.truetype(p,n)
    except OSError: return ImageFont.load_default()
BG=(22,7,9);NEON=(251,146,60);TEXTO=(255,237,213);SUAVE=(253,186,116);VIDRO=(46,18,20)
def cartao(d,xy,r=24): d.rounded_rectangle(xy,r,fill=VIDRO,outline=(150,80,50),width=2)
def desenhar(palavra="embarazada",parece="embaraçada",significa="grávida",placar="7/8"):
    im=Image.new("RGB",(1200,750),BG);d=ImageDraw.Draw(im)
    for i in range(28): d.ellipse([-220+i*8,-200+i*5,320,-200+i*5+440],outline=(110,45,20))
    d.text((48,38),"Espanhol Essencial",font=fonte(52,True),fill=TEXTO)
    d.text((50,102),"ARA 155 · primeiras frases e falsos amigos · 127.0.0.1:1550",font=fonte(20),fill=SUAVE)
    for i,c in enumerate(["todos","casa","comida","trabalho","pessoas","tempo"]):
        x=48+i*132;d.rounded_rectangle([x,140,x+120,178],19,fill=(234,88,12) if i==0 else VIDRO,outline=NEON)
        d.text((x+16,149),c,font=fonte(16),fill=TEXTO)
    cartao(d,[48,205,780,560])
    d.text((80,232),"PARECE, MAS NÃO É",font=fonte(15,True),fill=SUAVE)
    d.text((80,270),parece,font=fonte(40,True),fill=(252,165,165))
    d.line([80,318,80+len(parece)*23,300],fill=(239,68,68),width=4)
    d.ellipse([378,330,442,394],fill=(234,88,12));d.text((398,344),"×",font=fonte(36,True),fill=(255,255,255))
    d.text((480,232),f"{palavra} SIGNIFICA",font=fonte(15,True),fill=SUAVE)
    d.text((480,270),significa,font=fonte(44,True),fill=NEON)
    d.text((80,440),"Mi hermana está embarazada.",font=fonte(24,True),fill=TEXTO)
    d.text((80,478),"Minha irmã está grávida.",font=fonte(20),fill=SUAVE)
    d.rounded_rectangle([80,512,360,552],20,fill=(234,88,12))
    d.text((104,522),"Próximo falso amigo →",font=fonte(17,True),fill=(255,255,255))
    for i,(n,r) in enumerate([("20","falsos amigos"),("12","frases"),(placar,"no quiz")]):
        x=812+i*118;cartao(d,[x,205,x+108,330],20)
        d.text((x+16,228),n,font=fonte(32,True),fill=NEON);d.text((x+12,282),r,font=fonte(13),fill=SUAVE)
    cartao(d,[812,355,1152,560]);d.text((838,378),"Quiz de falsos amigos",font=fonte(22,True),fill=TEXTO)
    d.text((838,420),"¿Qué significa vaso?",font=fonte(20,True),fill=TEXTO)
    for i,o in enumerate(["copo","vaso de planta","taça"]):
        y=458+i*34;d.rounded_rectangle([838,y,1126,y+28],14,fill=(6,95,70) if i==0 else (60,26,24),outline=NEON)
        d.text((852,y+5),o,font=fonte(15),fill=TEXTO)
    cartao(d,[48,585,1152,705]);d.text((80,606),"Primeiras frases",font=fonte(24,True),fill=TEXTO)
    for i,f in enumerate(["¡Buenos días!","Muchas gracias","La cuenta, por favor","Necesito ayuda"]):
        x=80+i*268;d.rounded_rectangle([x,650,x+250,688],16,fill=VIDRO,outline=NEON)
        d.text((x+16,659),f,font=fonte(16),fill=TEXTO)
    return im
desenhar().save(A/"print.png")
frames=[desenhar(placar="–"),desenhar("vaso","vaso de planta","copo","–"),
        desenhar("exquisito","esquisito","delicioso","7/8"),desenhar(placar="8/8")]
frames[0].save(A/"demo.gif",save_all=True,append_images=frames[1:],duration=900,loop=0)
print("assets em",A)
