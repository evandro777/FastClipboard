#!/usr/bin/env python3
"""Writes crates/app/translations/<lang>/LC_MESSAGES/fastclipboard.po (bundled by build.rs). Edit the table, run, commit.
Slint's default gettext context is the component name, so msgctxt is `Main` (UI) or `Tr` (strings built in Rust)."""
import os

OUT = os.path.join(os.path.dirname(__file__), "..", "crates", "app", "translations")
LANGS = ["pt_BR"]
# (context, msgid, [translation per LANGS])
T = [
    ("Main", "Search…", ["Pesquisar…"]),
    ("Main", "Copy some text or an image and it shows up here.", ["O que você copiar aparece aqui."]),
    ("Main", "No matches", ["Nenhum resultado"]),
    (
        "Main",
        "Enter paste · Alt+Enter options · PgUp/PgDn page · Shift+Del delete",
        ["Enter colar · Alt+Enter opções · PgUp/PgDn página · Shift+Del excluir"],
    ),
    (
        "Main",
        "Enter copy · Alt+Enter options · PgUp/PgDn page · Shift+Del delete",
        ["Enter copiar · Alt+Enter opções · PgUp/PgDn página · Shift+Del excluir"],
    ),
    ("Main", "Original", ["Original"]),
    ("Main", "Plain text", ["Texto simples"]),
    ("Main", "Text in the image (OCR)", ["Texto na imagem (OCR)"]),
    ("Main", "System", ["Sistema"]),
    ("Main", "Appearance", ["Aparência"]),
    ("Main", "Light", ["Claro"]),
    ("Main", "Dark", ["Escuro"]),
    ("Main", "Shortcut", ["Atalho"]),
    ("Main", "Automatic paste", ["Colar automaticamente"]),
    ("Main", "Set your shortcut in your desktop settings using this command.", ["Use este comando para configurar o atalho nas configurações do sistema."]),
    ("Main", "Copy command", ["Copiar comando"]),
    ("Main", "Clipboard: Wayland data-control", ["Área de transferência: Wayland data-control"]),
    ("Main", "Clipboard: desktop portal", ["Área de transferência: portal do sistema"]),
    ("Main", "Clipboard: XWayland compatibility", ["Área de transferência: compatibilidade XWayland"]),
    ("Main", "Clipboard monitoring unavailable", ["Monitoramento da área de transferência indisponível"]),
    ("Main", "Keyboard permission granted", ["Permissão de teclado concedida"]),
    ("Main", "Waiting for desktop permission", ["Aguardando permissão do sistema"]),
    ("Main", "Desktop permission required", ["Permissão do sistema necessária"]),
    ("Main", "Desktop permission denied or revoked", ["Permissão do sistema negada ou revogada"]),
    ("Main", "Automatic paste unavailable; paste manually.", ["Colagem automática indisponível; cole manualmente."]),
    ("Main", "Request permission", ["Solicitar permissão"]),
    ("Main", "Clipboard portal permission not granted.", ["Permissão do portal da área de transferência não concedida."]),
    ("Main", "Entries kept", ["Entradas guardadas"]),
    ("Main", "Language", ["Idioma"]),
    (
        "Main",
        "Also used to read text from images (OCR): this language first, then English, if their tesseract packs are installed.",
        ["Também usado para ler texto de imagens (OCR): este idioma primeiro, depois inglês, se os pacotes do tesseract estiverem instalados."],
    ),
    (
        "Main",
        "OCR is off: FastClipboard cannot start the tesseract of your system. Run this once (tesseract must be installed on the system too):",
        ["OCR desativado: o FastClipboard não consegue executar o tesseract do seu sistema. Execute isto uma vez (o tesseract também precisa estar instalado no sistema):"],
    ),
    (
        "Main",
        "OCR needs tesseract, which is not installed. Install it, with English, then see the help page.",
        ["O OCR precisa do tesseract, que não está instalado. Instale-o, com o inglês, e veja a página de ajuda."],
    ),
    (
        "Main",
        "OCR languages not installed: {}. Install them, then see the help page.",
        ["Idiomas do OCR não instalados: {}. Instale-os e veja a página de ajuda."],
    ),
    ("Main", "Help page", ["Página de ajuda"]),
    (
        "Main",
        "Use modifiers and one letter or digit, like Ctrl+Alt+V.",
        ["Use modificadores e uma letra ou dígito, como Ctrl+Alt+V."],
    ),
    (
        "Main",
        "That shortcut is already in use by another program.",
        ["Esse atalho já está em uso por outro programa."],
    ),
    ("Main", "Cancel", ["Cancelar"]),
    ("Main", "Close", ["Fechar"]),
    ("Main", "Start at login", ["Iniciar com o sistema"]),
    ("Main", "Clipboard history", ["Histórico da área de transferência"]),
    ("Main", "Clear history…", ["Limpar histórico…"]),
    ("Main", "Clear history?", ["Limpar o histórico?"]),
    (
        "Main",
        "Every copied text and image will be deleted. This cannot be undone.",
        ["Todos os textos e imagens copiados serão apagados. Isso não pode ser desfeito."],
    ),
    ("Main", "Clear history", ["Limpar histórico"]),
    ("Main", "Quit FastClipboard", ["Sair do FastClipboard"]),
    ("Main", "About", ["Sobre"]),
    ("Main", "Light and fast clipboard history for Linux.", ["Histórico da área de transferência leve e rápido para Linux."]),
    # The About card of the Fast family kit (about.slint): the same strings, in the same context, in every app.
    ("AboutCard", "Version {}", ["Versão {}"]),
    ("AboutCard", "Author: {}", ["Autor: {}"]),
    ("AboutCard", "License: {}", ["Licença: {}"]),
    ("AboutCard", "Close", ["Fechar"]),
    ("Main", "Preferences", ["Preferências"]),
    ("Tr", "Preferences…", ["Preferências…"]),
    ("Tr", "Image {}×{} · {} KB", ["Imagem {}×{} · {} KB"]),
    ("Tr", "Open", ["Abrir"]),
    ("Tr", "Quit", ["Sair"]),
    ("Tr", "now", ["agora"]),
    ("Tr", "{} min", ["{} min"]),
    ("Tr", "{} h", ["{} h"]),
    ("Tr", "{} d", ["{} d"]),
]

q = lambda s: '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'
for i, lang in enumerate(LANGS):
    d = f"{OUT}/{lang}/LC_MESSAGES"
    os.makedirs(d, exist_ok=True)
    with open(f"{d}/fastclipboard.po", "w") as f:
        f.write(f'msgid ""\nmsgstr ""\n"Content-Type: text/plain; charset=UTF-8\\n"\n"Language: {lang}\\n"\n')
        for ctx, msgid, tr in T:
            assert len(tr) == len(LANGS) and tr[i].count("{}") == msgid.count("{}"), msgid
            f.write(f"\nmsgctxt {q(ctx)}\nmsgid {q(msgid)}\nmsgstr {q(tr[i])}\n")
