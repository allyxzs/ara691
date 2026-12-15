#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif do ARA 691 com PIL.

Desenha a mala de viagem de couro coberta de adesivos de destinos,
a lista colada com fita, a etiqueta de bagagem e o cartão de embarque.
No GIF, os adesivos vão sendo colados um a um e a lista ganha os ✓.
"""
import math
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ASSETS = os.path.join(RAIZ, "assets")

FONTE = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
FONTE_NORMAL = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
FONTE_SERIF = "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"


def fonte(tamanho, serif=False, normal=False):
    caminho = FONTE_SERIF if serif else (FONTE_NORMAL if normal else FONTE)
    return ImageFont.truetype(caminho, tamanho)


FUNDO = (34, 51, 58)
COURO = (124, 79, 36)
COURO_ESCURO = (74, 47, 24)
CREME = (247, 236, 210)
PAPEL = (255, 253, 240)
TINTA = (43, 33, 24)

ADESIVOS = [
    # (texto, sub, cor, x_rel, y_rel, rx, ry, ângulo)
    ("KYOTO", "JAPÃO", (46, 125, 107), 0.16, 0.30, 62, 36, -11),
    ("REYKJAVÍK", "ISLÂNDIA", (58, 110, 165), 0.86, 0.27, 50, 50, 9),
    ("MARRAKESH", "MARROCOS", (201, 147, 43), 0.11, 0.80, 66, 34, 7),
    ("CUSCO", "PERU", (107, 78, 142), 0.90, 0.80, 48, 48, -8),
    ("HANOI", "VIETNÃ", (46, 95, 116), 0.78, 0.13, 54, 28, 5),
    ("LISBOA", "PRÓXIMO DESTINO", (181, 83, 60), 0.50, 0.20, 118, 52, -3),
]

TAREFAS = [
    ("Conferir validade do passaporte", "vencida", (181, 83, 60), False),
    ("Reservar hospedagem em Alfama", "feita", (46, 125, 107), True),
    ("Comprar seguro viagem", "próxima", (217, 123, 41), False),
    ("Avisar o banco e separar euros", "ok", (58, 110, 165), False),
    ("Check-in online do voo de ida", "ok", (58, 110, 165), False),
    ("Montar a mala de mão", "ok", (58, 110, 165), False),
]


def adesivo(texto, sub, cor, rx, ry, angulo):
    camada = Image.new("RGBA", (rx * 2 + 8, ry * 2 + 8), (0, 0, 0, 0))
    d = ImageDraw.Draw(camada)
    d.ellipse([4, 4, rx * 2 + 4, ry * 2 + 4], fill=cor + (255,),
              outline=(255, 248, 230, 255), width=4)
    tam = 21 if rx >= 100 else (16 if rx >= 60 else 13)
    f = fonte(tam)
    caixa = d.textbbox((0, 0), texto, font=f)
    d.text(((rx * 2 + 8 - (caixa[2] - caixa[0])) / 2, ry - tam + 2),
           texto, font=f, fill=(255, 248, 230, 255))
    fs = fonte(10, normal=True)
    caixa = d.textbbox((0, 0), sub, font=fs)
    d.text(((rx * 2 + 8 - (caixa[2] - caixa[0])) / 2, ry + tam - 8),
           sub, font=fs, fill=(255, 248, 230, 255))
    return camada.rotate(angulo, expand=True, resample=Image.BICUBIC)


def cena(largura, altura, n_adesivos, n_tarefas, com_etiqueta):
    img = Image.new("RGB", (largura, altura), FUNDO)
    d = ImageDraw.Draw(img)
    # carpete de aeroporto: listras diagonais discretas
    for x in range(-altura, largura, 46):
        d.line([(x, altura), (x + altura, 0)], fill=(38, 58, 66), width=3)
    d.text((36, 22), "ARA 691 — Automações de Viagem", font=fonte(30, serif=True),
           fill=CREME)
    d.text((38, 62), "check-in, documentos e roteiro preparados no automático",
           font=fonte(17, normal=True), fill=(203, 185, 143))

    # ---- mala ----
    mx0, my0 = int(largura * 0.05), int(altura * 0.20)
    mx1, my1 = int(largura * 0.66), int(altura * 0.94)
    # alça
    cx = (mx0 + mx1) // 2
    d.arc([cx - 105, my0 - 62, cx + 105, my0 + 40], 180, 360,
          fill=COURO_ESCURO, width=16)
    d.rounded_rectangle([cx - 58, my0 - 72, cx + 58, my0 - 44], 12,
                        fill=(107, 68, 35), outline=COURO_ESCURO, width=3)
    d.rounded_rectangle([mx0, my0, mx1, my1], 36, fill=COURO,
                        outline=COURO_ESCURO, width=6)
    # cintas
    for fracao in (0.13, 0.87):
        x = int(mx0 + (mx1 - mx0) * fracao)
        d.rectangle([x - 24, my0 + 4, x + 24, my1 - 4], fill=(84, 52, 26))
        d.line([(x - 24, my0 + 4), (x - 24, my1 - 4)], fill=(60, 37, 18), width=3)
        d.line([(x + 24, my0 + 4), (x + 24, my1 - 4)], fill=(60, 37, 18), width=3)
    # costura tracejada
    for i in range(0, mx1 - mx0 - 36, 22):
        d.line([(mx0 + 18 + i, my0 + 16), (mx0 + 30 + i, my0 + 16)],
               fill=(232, 207, 159), width=3)
        d.line([(mx0 + 18 + i, my1 - 16), (mx0 + 30 + i, my1 - 16)],
               fill=(232, 207, 159), width=3)
    # cantoneiras e fechos de latão
    for (x, y) in [(mx0, my0), (mx1 - 58, my0), (mx0, my1 - 58), (mx1 - 58, my1 - 58)]:
        d.rounded_rectangle([x, y, x + 58, y + 58], 18, fill=(217, 179, 108),
                            outline=(110, 82, 31), width=3)
    for y in (my0 + 14, my1 - 56):
        d.rounded_rectangle([cx - 36, y, cx + 36, y + 42], 9,
                            fill=(227, 192, 120), outline=(110, 82, 31), width=4)
        d.ellipse([cx - 8, y + 8, cx + 8, y + 24], fill=COURO_ESCURO)

    # adesivos colados (um a um no GIF; LISBOA é o último, o maior)
    for texto, sub, cor, fx, fy, rx, ry, ang in ADESIVOS[:n_adesivos]:
        camada = adesivo(texto, sub, cor, rx, ry, ang)
        x = int(mx0 + (mx1 - mx0) * fx) - camada.width // 2
        y = int(my0 + (my1 - my0) * fy) - camada.height // 2
        img.paste(camada, (x, y), camada)
    d = ImageDraw.Draw(img)

    # ---- lista de papel colada com fita ----
    if n_tarefas > 0:
        lx0, ly0 = int(largura * 0.17), int(altura * 0.42)
        lx1, ly1 = int(largura * 0.56), int(altura * 0.90)
        d.rectangle([lx0 + 6, ly0 + 8, lx1 + 6, ly1 + 8], fill=(0, 0, 0))
        d.rectangle([lx0, ly0, lx1, ly1], fill=PAPEL)
        for y in range(ly0 + 58, ly1 - 8, 34):
            d.line([(lx0 + 12, y), (lx1 - 12, y)], fill=(217, 226, 236), width=2)
        d.rectangle([cx - 62, ly0 - 14, cx + 62, ly0 + 12], fill=(232, 217, 160))
        d.text((lx0 + 18, ly0 + 14), "LISTA COLADA NA MALA",
               font=fonte(18), fill=TINTA)
        y = ly0 + 64
        for titulo, status, cor, feita in TAREFAS[:n_tarefas]:
            d.rectangle([lx0 + 18, y + 2, lx0 + 36, y + 20], outline=(106, 90, 68),
                        width=2, fill=(255, 255, 255))
            if feita:
                d.text((lx0 + 20, y - 2), "✓", font=fonte(19), fill=(46, 125, 107))
            cor_texto = (140, 130, 115) if feita else TINTA
            d.text((lx0 + 46, y), titulo, font=fonte(15, normal=True),
                   fill=cor_texto)
            if feita:
                larg = d.textlength(titulo, font=fonte(15, normal=True))
                d.line([(lx0 + 46, y + 10), (lx0 + 46 + larg, y + 10)],
                       fill=cor_texto, width=2)
            selo = status.upper()
            larg = d.textlength(selo, font=fonte(11)) + 16
            d.rounded_rectangle([lx1 - 14 - larg, y, lx1 - 14, y + 21], 10, fill=cor)
            d.text((lx1 - 14 - larg + 8, y + 4), selo, font=fonte(11),
                   fill=(255, 248, 230))
            y += 34

    # ---- etiqueta de bagagem + cartão de embarque ----
    if com_etiqueta:
        ex0, ey0 = int(largura * 0.71), int(altura * 0.22)
        ex1, ey1 = int(largura * 0.97), int(altura * 0.58)
        d.line([(ex0 + 46, ey0 - 52), (ex0 + 36, ey0 + 18)],
               fill=(203, 185, 143), width=5)
        d.rounded_rectangle([ex0, ey0, ex1, ey1], 16, fill=CREME,
                            outline=(138, 106, 63), width=4)
        d.ellipse([ex0 + 24, ey0 + 18, ex0 + 48, ey0 + 42], fill=FUNDO,
                  outline=(176, 141, 79), width=4)
        d.text((ex0 + 62, ey0 + 16), "LISBOA, PORTUGAL", font=fonte(19), fill=TINTA)
        d.text((ex0 + 24, ey0 + 56), "2027-01-20 → 2027-01-30",
               font=fonte(14, normal=True), fill=(106, 90, 68))
        # barra de progresso 25%
        bx0, bx1, by = ex0 + 24, ex1 - 24, ey0 + 92
        d.rounded_rectangle([bx0, by, bx1, by + 22], 11, fill=(227, 211, 174),
                            outline=(138, 106, 63), width=2)
        fim = bx0 + int((bx1 - bx0) * 0.25)
        for x in range(bx0 + 3, fim, 16):
            d.line([(x, by + 19), (x + 10, by + 3)], fill=(46, 125, 107), width=7)
        d.text((ex0 + 24, by + 30), "25% pronta · 2 de 8 tarefas",
               font=fonte(15), fill=TINTA)
        d.text((ex0 + 24, by + 58), "36 dias para partir · 13 lembretes",
               font=fonte(15, normal=True), fill=TINTA)
        d.text((ex0 + 24, by + 86), "⚠ passaporte: alerta dos 6 meses",
               font=fonte(14), fill=(181, 83, 60))

        # cartão de embarque
        kx0, ky0 = int(largura * 0.71), int(altura * 0.64)
        kx1, ky1 = int(largura * 0.97), int(altura * 0.94)
        d.rounded_rectangle([kx0, ky0, kx1, ky1], 14, fill=PAPEL)
        d.rounded_rectangle([kx0, ky0, kx1, ky0 + 42], 14, fill=(46, 95, 116))
        d.rectangle([kx0, ky0 + 28, kx1, ky0 + 42], fill=(46, 95, 116))
        d.text((kx0 + 18, ky0 + 10), "✈ CARTÃO DE EMBARQUE", font=fonte(16),
               fill=(255, 248, 230))
        linhas = [
            "2026-12-15 — comprar seguro viagem",
            "2026-12-20 — avisar o banco",
            "2027-01-11 — check-in online (7d antes)",
            "2027-01-19 — montar a mala de mão",
        ]
        y = ky0 + 58
        for linha in linhas:
            d.text((kx0 + 18, y), linha, font=fonte(14, normal=True), fill=TINTA)
            y += 30
        for x in range(kx0 + 14, kx1 - 14, 18):
            d.line([(x, ky1 - 34), (x + 10, ky1 - 34)], fill=(179, 163, 126),
                   width=3)
    return img


def main():
    os.makedirs(ASSETS, exist_ok=True)
    print_img = cena(1200, 800, n_adesivos=len(ADESIVOS),
                     n_tarefas=len(TAREFAS), com_etiqueta=True)
    print_img.save(os.path.join(ASSETS, "print.png"))

    quadros = []
    # adesivos sendo colados, depois a lista, por fim etiqueta/cartão
    for n in range(0, len(ADESIVOS) + 1):
        quadros.append(cena(900, 600, n_adesivos=n, n_tarefas=0,
                            com_etiqueta=False))
    for n in (2, 4, len(TAREFAS)):
        quadros.append(cena(900, 600, n_adesivos=len(ADESIVOS), n_tarefas=n,
                            com_etiqueta=False))
    quadros.append(cena(900, 600, n_adesivos=len(ADESIVOS),
                        n_tarefas=len(TAREFAS), com_etiqueta=True))
    quadros.append(quadros[-1])
    quadros[0].save(os.path.join(ASSETS, "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=520, loop=0)
    print(f"print.png e demo.gif ({len(quadros)} quadros) em {ASSETS}")


if __name__ == "__main__":
    main()
