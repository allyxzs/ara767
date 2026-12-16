#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460): o paraquedista em queda
com o velame principal rasgado; no GIF a corda reserva é puxada, a copa
laranja abre e o altímetro de erro desacelera. Valores lidos da demo real."""
import math
import os
import re
import subprocess

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
W, H = 820, 460


def fonte(tam, negrito=False):
    nome = "DejaVuSerif-Bold.ttf" if negrito else "DejaVuSerif.ttf"
    caminho = f"/usr/share/fonts/truetype/dejavu/{nome}"
    return ImageFont.truetype(caminho, tam) if os.path.exists(caminho) else ImageFont.load_default()


def valores_demo():
    saida = subprocess.run([os.path.join(RAIZ, "bin", "ara767"), "demo"],
                           capture_output=True, text=True, check=True).stdout
    minuto = re.search(r"Gatilho disparou no minuto ([\d,]+)", saida).group(1)
    erros = re.findall(r"·\s+\d+ · ([\d,]+)%", saida)
    return minuto, erros


def nuvem(d, x, y, escala=1.0):
    d.rounded_rectangle([x, y, x + 170 * escala, y + 38 * escala], 19 * escala, fill=(255, 255, 255))
    d.ellipse([x + 26 * escala, y - 24 * escala, x + 96 * escala, y + 30 * escala], fill=(255, 255, 255))
    d.ellipse([x + 92 * escala, y - 16 * escala, x + 150 * escala, y + 30 * escala], fill=(255, 255, 255))


def copa(d, cx, cy, raio, cores, rasgada=False):
    """Velame em gomos; rasgada desenha duas metades tombadas."""
    if rasgada:
        for lado, ang in ((-1, -14), (1, 18)):
            x0 = cx + lado * 8
            pontos = []
            for t in range(0, 181, 10):
                a = math.radians(t)
                px = x0 + lado * abs(math.cos(a)) * raio * 0.82
                py = cy - math.sin(a) * raio * 0.42 + (px - x0) * math.tan(math.radians(ang)) * lado
                pontos.append((px, py))
            d.polygon(pontos + [(x0, cy)], fill=cores[0], outline=(23, 50, 74))
            for i in range(1, 4):
                fx = x0 + lado * raio * 0.82 * i / 4
                d.line([(fx, cy - raio * 0.40 * math.sqrt(max(0, 1 - (i / 4) ** 2))),
                        (fx, cy)], fill=cores[1], width=5)
        d.text((cx, cy + 16), "RASGADO", font=fonte(14, True), fill=(179, 38, 30), anchor="mm")
        return
    for i in range(8):
        a0, a1 = math.radians(i * 22.5), math.radians((i + 1) * 22.5)
        pontos = [(cx, cy)]
        for t in range(0, 11):
            a = a0 + (a1 - a0) * t / 10
            pontos.append((cx - math.cos(a) * raio, cy - math.sin(a) * raio * 0.46))
        d.polygon(pontos, fill=cores[i % 2], outline=(122, 45, 8))


def cena(quadro, total, minuto, erros):
    img = Image.new("RGB", (W, H), (169, 205, 228))
    d = ImageDraw.Draw(img)
    for y in range(H):
        t = y / H
        d.line([(0, y), (W, y)], fill=(int(127 + 90 * t), int(178 + 55 * t), int(212 + 28 * t)))
    d.ellipse([690, 26, 764, 100], fill=(247, 209, 84))
    nuvem(d, 36, 84)
    nuvem(d, 560, 150, 0.8)
    nuvem(d, 120, 300, 1.15)
    # chão = produção
    d.rectangle([0, 404, W, H], fill=(109, 138, 78))
    d.ellipse([560, 416, 730, 448], fill=(232, 226, 207), outline=(179, 38, 30), width=5)
    d.ellipse([608, 424, 682, 440], fill=(179, 38, 30))
    d.text((24, 428), "PRODUÇÃO", font=fonte(15, True), fill=(242, 247, 233))
    # aviãozinho
    d.text((24, 18), "DEPLOY 2.4.0 →", font=fonte(14, True), fill=(51, 86, 110))

    progresso = quadro / max(1, total - 1)          # 0 queda livre → 1 salvo
    abertura = max(0.0, min(1.0, (progresso - 0.35) / 0.4))
    cx = 410
    cy_saltador = 246 + int(46 * min(progresso / 0.35, 1.0)) - int(30 * abertura)
    # velame rasgado some quando a reserva abre
    if abertura < 0.9:
        copa(d, cx, cy_saltador - 128, 150, [(51, 86, 110), (70, 99, 124)], rasgada=True)
    if abertura > 0:
        raio = 30 + 150 * abertura
        copa(d, cx, cy_saltador - 118, raio, [(224, 123, 31), (245, 240, 226)])
        for lado in (-1, -0.5, 0, 0.5, 1):
            d.line([(cx + lado * raio, cy_saltador - 118), (cx, cy_saltador - 34)],
                   fill=(51, 86, 110), width=2)
    # saltador
    d.ellipse([cx - 17, cy_saltador - 34, cx + 17, cy_saltador], fill=(232, 185, 141),
              outline=(23, 50, 74), width=3)
    d.pieslice([cx - 22, cy_saltador - 48, cx + 22, cy_saltador - 8], 180, 360,
               fill=(179, 38, 30), outline=(124, 23, 16))
    d.rounded_rectangle([cx - 27, cy_saltador + 2, cx + 27, cy_saltador + 62], 10,
                        fill=(51, 86, 110), outline=(23, 50, 74), width=3)
    d.rectangle([cx - 24, cy_saltador + 10, cx + 24, cy_saltador + 38],
                fill=(224, 123, 31), outline=(122, 45, 8))
    d.text((cx, cy_saltador + 24), "RESERVA", font=fonte(9, True), fill=(255, 255, 255), anchor="mm")
    d.line([(cx - 12, cy_saltador + 62), (cx - 30, cy_saltador + 104)], fill=(70, 99, 124), width=13)
    d.line([(cx + 12, cy_saltador + 62), (cx + 34, cy_saltador + 100)], fill=(70, 99, 124), width=13)
    d.rectangle([cx - 96, cy_saltador + 108, cx + 96, cy_saltador + 132],
                fill=(253, 250, 242), outline=(179, 38, 30), width=2)
    d.text((cx, cy_saltador + 120), "checkout 2.4.0 em queda", font=fonte(13, True),
           fill=(23, 50, 74), anchor="mm")
    # altímetro de erro
    ax, ay, ar = 712, 238, 58
    d.ellipse([ax - ar, ay - ar, ax + ar, ay + ar], fill=(253, 250, 242), outline=(23, 50, 74), width=6)
    idx = min(len(erros) - 1, int(progresso * len(erros)))
    ang = math.radians(210 - idx * 24 - abertura * 40)
    d.line([(ax, ay), (ax + 42 * math.cos(ang), ay - 42 * math.sin(ang))],
           fill=(179, 38, 30), width=5)
    d.text((ax, ay + 34), f"ERRO {erros[idx]}%", font=fonte(11, True), fill=(23, 50, 74), anchor="mm")
    # botão de emergência
    bx, by = 104, 238
    d.rounded_rectangle([bx - 74, by - 84, bx + 74, by + 84], 12, fill=(51, 51, 51),
                        outline=(28, 28, 28), width=4)
    d.ellipse([bx - 56, by - 56, bx + 56, by + 56], outline=(255, 255, 255), width=3)
    apertado = 6 if 0.3 < progresso < 0.5 else 0
    d.ellipse([bx - 46, by - 46 + apertado, bx + 46, by + 46 + apertado],
              fill=(179, 38, 30), outline=(124, 23, 16), width=4)
    d.text((bx, by - 12 + apertado), "PUXAR A", font=fonte(14, True), fill=(255, 255, 255), anchor="mm")
    d.text((bx, by + 6 + apertado), "CORDA", font=fonte(14, True), fill=(255, 255, 255), anchor="mm")
    d.text((bx, by + 68), "ARA 767", font=fonte(15, True), fill=(247, 209, 84), anchor="mm")
    # título / veredito
    d.text((410, 24), "ARA 767 · Rollback Automático", font=fonte(25, True),
           fill=(23, 50, 74), anchor="ma")
    if abertura >= 1:
        d.rounded_rectangle([252, 56, 568, 90], 6, fill=(253, 250, 242), outline=(179, 38, 30), width=3)
        d.text((410, 73), f"ROLLBACK no minuto {minuto} — reserva aberta!",
               font=fonte(16, True), fill=(179, 38, 30), anchor="mm")
    return img


def main():
    minuto, erros = valores_demo()
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    total = 14
    cena(total - 1, total, minuto, erros).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(q, total, minuto, erros) for q in range(total)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=240, loop=0)
    print("print.png e demo.gif gerados")


if __name__ == "__main__":
    main()
