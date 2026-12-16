#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif do ARA 107 (só PIL).

Cena: grafite escuro com vermelho neon — grafo de commits como herói
(duas linhas, main e ideias, juntando no merge), cartões arredondados
com o log e números grandes. No GIF, os commits nascem um a um.
Dados reais da demo (5 commits, 2 branches, 4 arquivos). Determinístico.
"""
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ASSETS = os.path.join(RAIZ, "assets")
W, H = 960, 540

SANS = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
SANS_B = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
MONO = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"

VERMELHO = (244, 63, 94)
ROSA = (251, 113, 133)
TEXTO = (243, 244, 246)
SUAVE = (156, 163, 175)
VIDRO = (36, 37, 44)

# (x, lane, rótulo, merge?) — história real da demo
COMMITS = [
    (150, 0, "primeiro commit", False),
    (330, 0, "receita do bolo", False),
    (510, 1, "ideia da cobertura", False),
    (690, 0, "lista de compras", False),
    (850, 0, "merge ideias", True),
]
PAIS = [(0, 1), (1, 2), (1, 3), (3, 4), (2, 4)]
LANES = [(0, "main ← você está aqui"), (1, "ideias")]
Y_LANE = {0: 238, 1: 330}


def fonte(caminho, tamanho):
    return ImageFont.truetype(caminho, tamanho)


def cena(visiveis=len(COMMITS)):
    img = Image.new("RGB", (W, H), (23, 24, 28))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        t = y / H
        d.line([(0, y), (W, y)], fill=(int(16 + 7 * t), int(17 + 6 * t), int(22 + 6 * t)))
    d.ellipse([640, -280, 1180, 190], fill=(59, 10, 22))
    d.ellipse([-240, 340, 300, 780], fill=(35, 36, 43))

    d.rounded_rectangle([28, 24, 80, 76], radius=15, fill=(31, 32, 38),
                        outline=VERMELHO, width=2)
    d.text((54, 50), "⑂", font=fonte(SANS_B, 26), fill=ROSA, anchor="mm")
    d.text((96, 38), "ARA 107 · Git do Zero", font=fonte(SANS_B, 25), fill=TEXTO)
    d.text((96, 68), "Versionamento essencial para quem está começando",
           font=fonte(SANS, 15), fill=SUAVE)
    d.rounded_rectangle([700, 34, 932, 66], radius=16, fill=VERMELHO + (22,),
                        outline=VERMELHO)
    d.text((816, 50), "simulação local · 127.0.0.1:1070", font=fonte(SANS, 12.5),
           fill=(254, 205, 211), anchor="mm")

    d.rounded_rectangle([28, 96, 932, 416], radius=22, fill=VIDRO + (170,),
                        outline=VERMELHO + (60,), width=1)
    d.text((52, 118), "O grafo da sua história", font=fonte(SANS_B, 16), fill=TEXTO)
    d.text((52, 142), "Cada círculo é um commit — uma foto dos arquivos.",
           font=fonte(SANS, 13), fill=SUAVE)
    for lane, rotulo in LANES:
        y = Y_LANE[lane]
        d.line([(52, y), (908, y)], fill=(255, 255, 255, 22), width=2)
        d.text((52, y - 34), rotulo, font=fonte(SANS_B, 12.5),
               fill=ROSA if lane == 0 else SUAVE)
    pontos = [(x, Y_LANE[lane]) for x, lane, _, _ in COMMITS]
    for pai, filho in PAIS:
        if filho >= visiveis:
            continue
        x1, y1 = pontos[pai]
        x2, y2 = pontos[filho]
        mx = (x1 + x2) // 2
        d.line([(x1, y1), (mx, y1), (mx, y2), (x2, y2)],
               fill=VERMELHO + (170,), width=3)
    for i, (x, lane, rotulo, merge) in enumerate(COMMITS[:visiveis]):
        y = Y_LANE[lane]
        if merge:
            d.ellipse([x - 24, y - 24, x + 24, y + 24], fill=VERMELHO + (55,))
            d.ellipse([x - 16, y - 16, x + 16, y + 16], fill=VERMELHO,
                      outline=(254, 205, 211), width=3)
        else:
            d.ellipse([x - 15, y - 15, x + 15, y + 15], fill=(31, 32, 38),
                      outline=VERMELHO, width=3)
        d.text((x, y + 34), rotulo, font=fonte(SANS, 12), fill=TEXTO, anchor="mm")

    numeros = [("5", "commits guardados"), ("2", "branches"),
               ("4", "arquivos na mesa"), ("main", "branch atual (HEAD)")]
    for i, (valor, rotulo) in enumerate(numeros):
        x0 = 28 + i * 228
        d.rounded_rectangle([x0, 432, x0 + 212, 512], radius=18, fill=VIDRO + (165,),
                            outline=VERMELHO + (55,))
        d.text((x0 + 18, 450), valor, font=fonte(SANS_B, 32), fill=ROSA)
        d.text((x0 + 18, 490), rotulo, font=fonte(SANS, 11.5), fill=SUAVE)
    return img


def main():
    os.makedirs(ASSETS, exist_ok=True)
    cena().save(os.path.join(ASSETS, "print.png"))
    quadros = [cena(visiveis=n) for n in range(1, len(COMMITS) + 1)]
    quadros += [cena(), cena()]
    quadros[0].save(os.path.join(ASSETS, "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=700, loop=0)
    print(f"print.png e demo.gif ({len(quadros)} quadros) em {ASSETS}")


if __name__ == "__main__":
    main()
