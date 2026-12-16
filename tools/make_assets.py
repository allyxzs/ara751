#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) desenhando o boletim
escolar do ARA 751 com os valores reais da demo (lidos da saída do
binário): as notas das disciplinas são lançadas linha a linha à caneta
e, no último quadro, o carimbo desce torto sobre a média final."""
import pathlib
import re
import subprocess

from PIL import Image, ImageDraw, ImageFont

RAIZ = pathlib.Path(__file__).resolve().parent.parent
W, H = 820, 460

CARTEIRA = (138, 107, 74)
CARTEIRA_LINHA = (122, 93, 63)
PAPEL = (253, 250, 240)
PAUTA = (185, 207, 227)
MARGEM = (229, 163, 163)
TINTA = (46, 42, 36)
MARROM = (91, 74, 51)
AZUL = (29, 78, 158)
LARANJA = (176, 106, 0)
VERMELHA = (192, 39, 45)
TRILHO = (239, 232, 213)
BORDA = (201, 191, 165)


def fonte(tamanho, negrito=False):
    nome = "DejaVuSerif-Bold.ttf" if negrito else "DejaVuSerif.ttf"
    caminho = f"/usr/share/fonts/truetype/dejavu/{nome}"
    if pathlib.Path(caminho).exists():
        return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def valores_demo():
    saida = subprocess.run(
        [str(RAIZ / "bin" / "ara751"), "demo"],
        capture_output=True, text=True, check=True,
    ).stdout
    disciplinas = re.findall(
        r"^  (Assertividade|Velocidade|Unicidade|Cobertura|Estabilidade)\s+"
        r"([\d,]+) \((\w)\)",
        saida, re.M,
    )
    media = re.search(r"Nota final: ([\d,]+)/10 \(conceito (\w)\) — (\S+)", saida)
    return disciplinas, media.group(1), media.group(2), media.group(3)


def cor_nota(nota):
    if nota >= 7:
        return AZUL
    if nota >= 5:
        return LARANJA
    return VERMELHA


def cena(quadro, total_quadros, disciplinas, media, conceito, carimbo):
    img = Image.new("RGB", (W, H), CARTEIRA)
    d = ImageDraw.Draw(img)
    for i in range(7):
        y = 30 + i * 68
        d.line([(0, y), (W, y)], fill=CARTEIRA_LINHA, width=4)
    # folha pautada do boletim
    d.rectangle([70, 22, 750, 438], fill=PAPEL, outline=BORDA, width=2)
    d.line([(118, 22), (118, 438)], fill=MARGEM, width=2)
    for i in range(13):
        y = 96 + i * 27
        d.line([(70, y), (750, y)], fill=PAUTA, width=1)
    for y in (80, 230, 380):
        d.ellipse([86, y - 9, 104, y + 9], fill=CARTEIRA, outline=BORDA, width=2)
    # cabeçalho
    d.text((410, 38), "ESCOLA DE ENGENHARIA DE SOFTWARE", font=fonte(14, True),
           fill=MARROM, anchor="ma")
    d.text((410, 58), "Boletim da suíte — ARA 751", font=fonte(27, True),
           fill=TINTA, anchor="ma")
    d.text((140, 92), 'aluna: suíte "loja-virtual" · 16 testes · referência 2026-12-16',
           font=fonte(14), fill=MARROM)
    progresso = quadro / max(1, total_quadros - 1)
    # disciplinas lançadas uma a uma
    for i, (nome, nota_txt, conceito_d) in enumerate(disciplinas):
        y = 128 + i * 40
        d.text((140, y), nome, font=fonte(19), fill=TINTA)
        d.rectangle([330, y + 2, 560, y + 18], fill=TRILHO, outline=BORDA)
        d.line([(491, y - 2), (491, y + 22)], fill=TINTA, width=2)  # marca do 7
        lancada = progresso * 6 > i + 0.4
        if lancada:
            nota = float(nota_txt.replace(",", "."))
            d.rectangle([330, y + 2, 330 + nota * 23, y + 18], fill=cor_nota(nota))
            d.text((580, y - 4), f"{nota_txt} ({conceito_d})", font=fonte(24, True),
                   fill=cor_nota(nota))
    d.text((491, 112), "média 7", font=fonte(11), fill=MARROM, anchor="ma")
    # média final
    if progresso > 0.72:
        d.text((140, 348), "Média final:", font=fonte(20), fill=TINTA)
        d.text((272, 334), media, font=fonte(44, True),
               fill=cor_nota(float(media.replace(",", "."))))
        d.text((352, 356), f"(conceito {conceito})", font=fonte(17), fill=MARROM)
    # assinatura
    d.line([(140, 414), (330, 414)], fill=MARROM, width=2)
    d.text((235, 418), "assinatura da professora", font=fonte(11), fill=MARROM,
           anchor="ma")
    pontos = [(165 + j * 14, 406 - (12 if j % 2 else 0)) for j in range(11)]
    d.line(pontos, fill=AZUL, width=3)
    # carimbo descendo torto no fim
    if progresso > 0.8:
        escala = 1.35 - 0.35 * min(1.0, (progresso - 0.8) / 0.2)
        largura, altura = int(284 * escala), int(62 * escala)
        cx, cy = 572, 382
        selo = Image.new("RGBA", (largura, altura), (0, 0, 0, 0))
        ds = ImageDraw.Draw(selo)
        cor = cor_nota(float(media.replace(",", "."))) + (225,)
        ds.rounded_rectangle([4, 4, largura - 5, altura - 5], radius=10,
                             outline=cor, width=6)
        ds.text((largura / 2, altura / 2), carimbo,
                font=fonte(int(27 * escala), True), fill=cor, anchor="mm")
        selo = selo.rotate(9, expand=True, resample=Image.BICUBIC)
        img.paste(selo, (cx - selo.width // 2, cy - selo.height // 2), selo)
    return img


def main():
    disciplinas, media, conceito, carimbo = valores_demo()
    quadros = 12
    imagens = [cena(i, quadros, disciplinas, media, conceito, carimbo)
               for i in range(quadros)]
    imagens[-1].save(RAIZ / "assets" / "print.png")
    imagens[0].save(
        RAIZ / "assets" / "demo.gif",
        save_all=True, append_images=imagens[1:],
        duration=420, loop=0,
    )
    print(f"print.png e demo.gif ({quadros} quadros) gerados — "
          f"média {media} ({conceito}), carimbo {carimbo}, "
          f"{len(disciplinas)} disciplinas")


if __name__ == "__main__":
    main()
