# WallOff — Otimizador de Wallpaper Engine e Modo Jogo para KDE Plasma 6

🇺🇸 **[English version (README.md)](README.md)** · 🇪🇸 **[Versión en Español (README.es.md)](README.es.md)**

> **Transparência / Aviso de uso de IA:**  
> Este guia, os scripts em Bash e o **aplicativo desktop Tauri v2 (Rust + HTML/CSS/JS)** (`app/`) deste repositório foram criados com **assistência de IA** durante testes e diagnósticos reais em um PC com **CachyOS / Arch Linux + KDE Plasma 6 (Wayland) + AMD RX 7600 (8 GB)**. Tudo aqui foi testado na prática, o código-fonte é aberto e legível, e as Releases incluem checksum SHA-256.  
> Este é um projeto independente da comunidade — não é afiliado ao Wallpaper Engine nem aos mantenedores do `wallpaper-engine-kde-plugin`. Distribuído sob licença MIT ("como está") apenas para ajudar quem passa pelos mesmos problemas.

---

## O que este repositório resolve

1. **Plugin moderno para KDE Plasma 6** ([CaptSilver/wallpaper-engine-kde-plugin](https://github.com/CaptSilver/wallpaper-engine-kde-plugin) `v1.5.4+`) com suporte nativo ao Wallpaper Engine 2.9, Audio Responsive, partículas, customização e Vulkan.
2. **Bug de animações aceleradas em sistemas `pt_BR`** (`LC_NUMERIC=C` no `plasma-plasmashell.service`).
3. **Modo Jogo via atalho global (`Ctrl+Shift+'`)**: alterna instantaneamente todos os monitores entre o Wallpaper Engine e sua imagem estática selecionada (via D-Bus, sem reiniciar o `plasmashell`), liberando **~450–700 MB de VRAM** antes de jogar.
4. **Otimização de GPU e VRAM** para quem joga (`Fps=30`, `MsaaMode=1`, `PauseMode=2`, `PauseFilterByScreen=false`).
5. **Tela de bloqueio congelando no 1º frame** (`kscreenlockerrc`).
6. **App Windows do Wallpaper Engine não abrindo no Steam/Proton** (`GE-Proton` / `icudt68.dll`).
7. **Visualizadores de áudio aparecendo como retângulo branco** (erro de índice `float` em shaders GLSL no Vulkan).

---

## WallOff — Aplicativo Desktop (Recomendado)

Este repositório inclui o **WallOff** (anteriormente *Wallpaper Engine KDE Helper*, `app/`), um aplicativo nativo leve para Linux feito em **Tauri v2 (Rust + HTML/CSS/JS)**, organizado em **4 abas claras** (**Início**, **Gamer**, **Atualizações**, **Manutenção**) em **Português, Inglês e Espanhol**:

- **Aba Início:** resumo em 1 frase (*"Tudo certo"*), **Monitor de GPU / VRAM** ao vivo (AMD sysfs + fallback NVIDIA `nvidia-smi`), botão grande do **Modo Jogo**, última economia medida e primeiros passos guiados se faltar algo.
- **Aba Gamer:**
  - **Modo Jogo Automático** (`we-kde-autogame.service`, `systemd --user`) com **Avançado recolhido** (atraso configurável `0s`–`30s` e lista de exceções por AppId/processo).
  - **Modo Jogo Manual** (preserva cada monitor; travado enquanto o Automático estiver ligado), **Modo Bateria (Notebooks)**, **Pausa Global em Tela Cheia** e **Slider de FPS (`5–60 FPS` com encaixe magnético) + `MSAA Desligado`**.
  - **Teste visual de Economia de VRAM (~3s):** usa a mediana de 3 leituras antes e depois do Modo Jogo, restaura os wallpapers mesmo em erro, mostra barras proporcionais antes/depois + número-herói (`%` da GPU total) e botão **Copiar resultado**.
- **Aba Atualizações:** badge numérico quando houver novidade, aviso de compatibilidade do `kconfig`/KDE Frameworks antes de atualizar o plugin e botão **Atualizar Tudo (Ordem Segura)**.
- **Aba Manutenção:** Fix `LC_NUMERIC=C`, gravador de atalho global, **Manter na Bandeja ao Fechar** (opcional, desligado por padrão = 0 MB RAM ao fechar), limpeza de cache, dicas rápidas, Log recolhido + **Log do Automático** + **Copiar Diagnóstico** e **Desinstalação segura** em 3 grupos (seus wallpapers do Steam nunca são apagados). Veja o [CHANGELOG.md](CHANGELOG.md).

#### Capturas de tela (dados de exemplo — v1.4.1)

| Aba Início | Aba Gamer & Teste de VRAM |
| :---: | :---: |
| ![Aba Início](docs/screenshots/app-pt-home.webp) | ![Aba Gamer & Teste de VRAM](docs/screenshots/app-pt-br.webp) |

### Instalação rápida (1 comando)
Instala o binário (com **verificação SHA-256 obrigatória** via `SHA256SUMS.txt`), o ícone e o atalho no menu do KDE com um único comando:
```bash
curl -fsSL https://raw.githubusercontent.com/RixusDev/wallpaper-engine-kde-linux-guide/main/scripts/install-app.sh | bash
```
Ou baixe o **`.AppImage`** / binário `we-kde-helper` direto na aba **[Releases do GitHub](https://github.com/RixusDev/wallpaper-engine-kde-linux-guide/releases)** (na primeira abertura, o próprio aplicativo cria automaticamente o ícone e o atalho no menu do KDE; auto-update para AppImage também é suportado).

> **Dependências do binário nativo:** No Arch / CachyOS, o binário nativo usa `webkit2gtk-4.1` e (opcionalmente, para o ícone na bandeja) `libayatana-appindicator`:
> ```bash
> sudo pacman -S --needed webkit2gtk-4.1 libayatana-appindicator
> ```
> Prefere não instalar dependências extras? Use o **`.AppImage`** das Releases.

> **Compatibilidade e desinstalação segura:** Testado em **CachyOS / Arch Linux** (KDE Plasma 6 / Wayland). Você pode desinstalar cada item opcional separadamente ou usar o botão **Desinstalar Tudo (Seguro)** dentro do próprio app para remover binário, atalho, ícone, serviço de Modo Jogo Automático, Modo Jogo, `LC_NUMERIC=C`, cache de shaders e o clone local — seus wallpapers do Steam nunca são apagados.

---

## 1. Use o plugin atualizado (`CaptSilver/wallpaper-engine-kde-plugin`)

O fork antigo (`com.github.catsout.wallpaperEngineKde`) tem menos compatibilidade com efeitos modernos e com o Wallpaper Engine 2.9+.

- Use o fork mantido: **[CaptSilver/wallpaper-engine-kde-plugin](https://github.com/CaptSilver/wallpaper-engine-kde-plugin)** (`v1.5.4` ou superior).
- No Arch / CachyOS, garanta que o sistema esteja atualizado (`sudo pacman -Syu`) antes de instalar o pacote `.pkg.tar.zst` pronto da aba **Releases** (versões antigas do KDE Frameworks / `kconfig` podem não ter símbolos novos como `KConfig::syncNow`):
  ```bash
  sudo pacman -Syu
  sudo pacman -U wallpaper-engine-kde-plugin-*.pkg.tar.zst
  ```
- O ID do plugin no Plasma é `com.github.captsilver.wallpaperEngineKde`.
- A versão `v1.5.4+` já inclui suporte nativo aos shaders do **Wallpaper Engine 2.9** (`_rt_FullDepthBuffer`, *soft-blending*, `g_ParticleNearFadePlane`) e recuperação automática em falhas de GPU.

---

## 2. Corrija efeitos acelerados em sistemas em Português (`LC_NUMERIC=C`)

Em sistemas com locale `pt_BR.UTF-8` (ou qualquer idioma que use vírgula `,` como separador decimal), funções como `std::stof()` no renderizador podem truncar decimais (ex.: `0.5` virar `0`), deixando partículas e efeitos com velocidade ou comportamento errados.

### Instalação rápida (revise o script antes)
```bash
./scripts/fix-lc-numeric.sh
```

### Ou manualmente
Crie `~/.config/systemd/user/plasma-plasmashell.service.d/lc_numeric.conf`:
```ini
[Service]
Environment=LC_NUMERIC=C
```
Depois recarregue e reinicie o Plasma:
```bash
systemctl --user daemon-reload
systemctl --user restart plasma-plasmashell.service
```

---

## 3. Modo Jogo (liberar VRAM com 1 atalho de teclado)

Pausar um wallpaper zera o uso de **GPU**, mas **não libera VRAM**, pois as texturas continuam carregadas na placa. Em GPUs de 8 GB, liberar ~500 MB antes de jogos pesados faz diferença.

O script [`scripts/wallpaper-game-mode.sh`](scripts/wallpaper-game-mode.sh):
- Usa `qdbus6` para alternar todos os monitores entre `com.github.captsilver.wallpaperEngineKde` e `org.kde.image` **instantaneamente**, sem reiniciar o `plasmashell`.
- **Preserva** exatamente a imagem estática e os wallpapers do Wallpaper Engine que você tiver escolhido em cada monitor.
- Exibe uma notificação discreta (*Modo Jogo: ATIVADO / DESATIVADO*).
- Não precisa de permissão de administrador (`sudo`).

### Instalação rápida (revise o script antes)
```bash
./scripts/install-game-mode.sh
```
> **Nota para teclado ABNT2:** ao pressionar `Ctrl + Shift + '`, o `Shift` gera o caractere `"`, então o instalador registra as três variações (`Ctrl+"`, `Ctrl+Shift+"` e `Ctrl+Shift+'`) no `kglobalaccel` para funcionar de forma confiável no Wayland. Você pode mudar ou remover o atalho depois em **Configurações do Sistema → Teclado → Atalhos → Alternar Modo Jogo (Wallpaper)**.

---

## 4. Configurações recomendadas para quem joga

Nas configurações do papel de parede (**Botão direito na área de trabalho → Configurar área de trabalho e papel de parede → aba Settings**) em cada monitor:

| Configuração | Valor recomendado | Por quê |
|---|---|---|
| **FPS** | `30` | Mantém fluidez ótima sem desperdiçar GPU (não altera os Hz do monitor) |
| **MSAA** | `Off` (`MsaaMode=1`) | Evita anti-aliasing 2x/4x pesado em cenas Vulkan sem perda visual perceptível |
| **Pause Mode** | `Maximized` (`2`) ou `Focus` (`1`) | Zera o uso de GPU enquanto você joga ou usa apps maximizados |
| **Filter By Screen** | Desmarcado (`PauseFilterByScreen=false`) | Pausa **todos** os monitores quando qualquer janela entra em tela cheia/maximizada |
| **Mpv Power Saving** | Ativado (`true`) | Reduz consumo em wallpapers de vídeo |

> **Dica de VRAM:** em monitores 1080p, prefira cenas 1080p (ou 1 monitor em Vídeo + 1 em Scene) em vez de duas cenas 4K simultâneas.

---

## 5. Tela de bloqueio (vídeo congelando no 1º frame)

Se você usa o Wallpaper Engine também na tela de bloqueio do KDE e o vídeo trava na primeira imagem, ajuste em `~/.config/kscreenlockerrc` dentro da seção `[Greeter][Wallpaper][com.github.captsilver.wallpaperEngineKde][General]`:

```ini
PauseMode=0
ScreenSaverPolicy=0
```

---

## 6. Fazendo o app Windows do Wallpaper Engine abrir pelo Steam (Proton)

Para gerenciar/baixar wallpapers pelo aplicativo oficial do Windows via Steam:
- Se o app fechar logo ao clicar em **Iniciar** com erro de `icudt68.dll` faltando no `Proton - Experimental`, vá em **Propriedades do Wallpaper Engine no Steam → Compatibilidade** e selecione **GE-Proton** (ou **Proton-CachyOS**).
- Se ainda não abrir por prefixo antigo corrompido, renomeie/faça backup de `<SteamLibrary>/steamapps/compatdata/431960` para o Steam gerar um prefixo limpo na próxima inicialização.

---

## 7. Troubleshooting rápido

### Reiniciar só o `plasmashell` (sem reiniciar o PC)
Se o wallpaper travar após sobrecarga de VRAM em algum jogo ou após muitas horas de sessão:
```bash
systemctl --user restart plasma-plasmashell.service
```

### Limpar cache de shaders do renderizador
```bash
rm -rf ~/.cache/wescene-renderer
systemctl --user restart plasma-plasmashell.service
```

### Tela de configurações do plugin abre toda em branco após atualizar para a `v1.5.4+`
Verifique o motivo nos logs:
```bash
journalctl --user -u plasma-plasmashell -n 60 --no-pager | grep -iE "wallpaper|captsilver|qml|error|symbol"
```
As duas causas mais comuns são:
1. **Cópia antiga em `~/.local/share` sobrescrevendo o pacote do sistema**: se você já tinha instalado o plugin manualmente em `~/.local/share/plasma/wallpapers/com.github.captsilver.wallpaperEngineKde` (ou o antigo `catsout`), remova essa pasta para o Plasma carregar o pacote novo de `/usr/share` e reinicie o Plasma (`systemctl --user restart plasma-plasmashell.service`).
2. **Sistema / KDE Frameworks desatualizado** (ex.: falta o símbolo `KConfig::syncNow` no `kconfig`): rode `sudo pacman -Syu` antes de instalar o `.pkg.tar.zst` pronto, ou compile a `v1.5.4+` direto do código-fonte na sua máquina.

### Visualizador de áudio aparece como um retângulo branco sólido
Alguns wallpapers da Oficina usam shaders customizados com índice `float` em arrays (ex.: `left[i]` / `right[i]` onde `i` é `float`). O HLSL no Windows aceita isso automaticamente, mas o `glslang` no Vulkan/Linux exige inteiro explícito (`left[int(i)]` / `right[int(i)]`).
- Você pode confirmar olhando os logs:
  ```bash
  journalctl --user -u plasma-plasmashell -n 50 --no-pager | grep -iE "glslang|shader|ERROR"
  ```
- Se aparecer `'[]' : scalar integer expression required`, o problema é esse shader específico do wallpaper (pode desativar o visualizador nas propriedades do wallpaper ou corrigir o cast para `int(...)` no shader).

### GPUs NVIDIA (ex.: GTX 1660 SUPER 6 GB) — `VK_ERROR_DEVICE_LOST` / Plasma fechando
Certas cenas Vulkan (**Scene**) podem disparar `VK_ERROR_DEVICE_LOST` (`VulkanRender.cpp`) dentro do `plasmashell` em NVIDIA Wayland mesmo no plugin `v1.5.4-1` e com FPS baixo.
- Se isso ocorrer, troque para imagem estática (o WallOff detecta esse erro na aba **Início** e oferece um botão **Modo Seguro** de 1 clique).
- Teste outra cena ou prefira wallpapers de **Vídeo** em vez de **Scene**, e confira `journalctl -k` procurando por códigos `NVRM: Xid`.

---

## Opções de Inicialização da Steam (Alternativa ao Modo Jogo Automático)

Se você preferir ativar o Modo Jogo apenas em jogos específicos da Steam em vez de deixar o serviço automático rodando, adicione nas **Propriedades do Jogo → Opções de Inicialização**:
```bash
~/.local/bin/wallpaper-game-mode.sh on && %command%; ~/.local/bin/wallpaper-game-mode.sh off
```

---

## Tabela de Compatibilidade

Apenas relatos verificados entram nesta tabela. Testou em outra distro ou GPU (especialmente **NVIDIA** ou **Intel**)? Clique em **Copiar Diagnóstico** no app e abra uma issue para adicionarmos aqui!

| Distro | Desktop / Sessão | GPU | Status | Observações |
|---|---|---|---|---|
| **CachyOS / Arch Linux** | KDE Plasma 6 (Wayland) | AMD Radeon RX 7600 (8 GB) | ✅ Verificado | Suporte completo (plugin nativo, Modo Jogo, Automático, VRAM ao vivo) |
| **CachyOS / Arch Linux** | KDE Plasma 6 (Wayland) | NVIDIA GTX 1660 SUPER (6 GB) | ⚠️ Parcial (depende da cena) | O WallOff funciona normalmente; algumas cenas Vulkan (ex.: Workshop `2030461737`) podem disparar `VK_ERROR_DEVICE_LOST` no `plasmashell` mesmo na `v1.5.4-1` — teste outra cena ou use wallpapers de Vídeo e cheque `NVRM: Xid` em `journalctl -k` |
| Outras distros / Intel | KDE Plasma 6 | NVIDIA / Intel | 🧪 Relatos bem-vindos | Fallback de VRAM via `nvidia-smi` incluído; instalação automática do plugin usa `pacman` (base Arch) |

---

## Alternativas

Este Helper é voltado para quem quer continuar usando o **plugin nativo do KDE Plasma 6 (`CaptSilver`)** integrado às configurações da área de trabalho. Se você preferir um gerenciador independente fora do `plasmashell` (ou usa GNOME, Hyprland, Niri, COSMIC ou Sway), confira o **[Waywallen](https://github.com/waywallen/waywallen)** + **[open-wallpaper-engine](https://github.com/waywallen/open-wallpaper-engine)**.

---

## Créditos e Aviso

- Todos os créditos pelo plugin do KDE e pelo renderizador de cenas vão para **[CaptSilver](https://github.com/CaptSilver/wallpaper-engine-kde-plugin)** e todos os contribuidores do projeto.
- Este repositório contém **apenas** documentação, scripts em Bash e o aplicativo desktop open-source em Tauri v2 (`app/`) — nenhum arquivo proprietário do Wallpaper Engine nem de wallpapers da Oficina Steam é incluído.
- Licenciado sob **MIT License** — veja [LICENSE](LICENSE). Sempre revise scripts antes de executá-los no seu sistema.
