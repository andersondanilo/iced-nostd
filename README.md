# iced-nostd

Fork `no_std` de [iced](https://github.com/iced-rs/iced) **0.14.0** (`iced_core`,
`iced_widget` e uma versão reduzida de `iced_runtime`), preparado para rodar em
microcontroladores sem sistema operacional, com o **ESP32-C2** como alvo
principal. Um renderer baseado em
[`embedded-graphics`](https://github.com/embedded-graphics/embedded-graphics)
ainda vai ser implementado; este repositório é a base para ele.

| Crate | Origem | O que é |
|---|---|---|
| `iced_core` | `iced/core` | Tipos base: layout, eventos, `Widget`, `Element`, traits de `Renderer`, temas |
| `iced_widget` | `iced/widget` | Widgets prontos (button, text, slider, scrollable, text_input, ...) |
| `iced_runtime` | `iced/runtime` (reduzido) | `UserInterface` + driver síncrono `Program`/`Instance` |
| `examples/smoke` | novo | Binário bare-metal que linka a pilha inteira para `riscv32imc-unknown-none-elf` |

O histórico do git começa com uma importação limpa do upstream (`731c1f6`,
tag `0.14.0`, commit `3997291f`); todas as mudanças do fork vêm depois e dá para
inspecioná-las com `git diff 731c1f6`.

## Por que um fork?

O ESP32-C2 usa um núcleo `riscv32imc`:

- **sem `std`** (`no_std` + `alloc`);
- **sem compare-and-swap atômico** (falta a extensão `A`). Por isso `alloc::sync::Arc`,
  `OnceLock`, `LazyLock`, `AtomicU64::fetch_add`, `bytes` e `smol_str` não existem ou
  não compilam;
- **sem FPU**: as funções de `f32` (`floor`, `sqrt`, `sin`...) não existem em `core`;
- **~272 KB de SRAM**.

## O que mudou em relação ao upstream

### `iced_core`
- `#![no_std]` + `alloc`. A feature opcional `std` serve só para conveniência no host
  (relógio real).
- **`time::Instant` próprio** (microssegundos, `u64`). Sem `std`,
  `Instant::now()` devolve um *frame clock* que o seu loop principal atualiza com
  `time::set_now(...)`. Isso mantém a biblioteca sem `unsafe` e independente de HAL.
- **`Rc` no lugar de `Arc`** (`Theme::Custom`, `image::Allocation`, `text::editor::Action::Paste`,
  `widget::operation::map`). O trait `widget::Operation` não exige mais `Send`.
- **`Bytes` próprio**: aponta para dados `'static` sem copiar (ideal para assets na
  flash) ou compartilha memória do heap com `Rc`.
- **`SmolStr` próprio**: strings de até 22 bytes inline, as maiores em `Rc<str>`.
- **`Animation` reimplementada** sem `lilt`, com a mesma API (`Easing`, `go`,
  `interpolate`, `repeat`, `auto_reverse`, ...).
- **Paletas estendidas pré-calculadas** (`theme/palette/generated.rs`) em vez de
  `LazyLock`: zero custo de inicialização e ficam na flash. Um teste confere que estão
  atualizadas (`ICED_REGENERATE_PALETTES=1 cargo test -p iced_core --features std generated_palettes`
  regenera).
- Matemática de float via `num-traits` + `libm`.
- IDs únicos (`widget::Id`, `window::Id`, `image::Id`) usam `fetch_add` quando o alvo
  tem CAS e load+store caso contrário.
- `image::Handle`: sem caminhos de arquivo. Variantes `Bytes` (codificado), `Rgba` e a
  nova `Raw { format, .. }` com `Format::{Rgb565Le, Rgb565Be, Rgb888, Gray8, BinaryColor, Rgba8888}`,
  para que o renderer use direto o formato nativo do display.
- Removidos: `svg`, `window::{settings, icon, screenshot}`, eventos de arrastar arquivos,
  `renderer::Headless`, detecção de tema via `ICED_THEME`.
- O renderer nulo (`()`) é compilado sempre, e não só em debug, para testes e checagens no alvo.

### `iced_widget`
- Depende só de `iced_core` (sem `iced_renderer`/`iced_graphics`/`iced_runtime`).
- **Sem parâmetros padrão de `Theme`/`Renderer`**, porque não existe um renderer padrão.
  Defina aliases no seu app (ou no futuro crate do renderer):
  ```rust
  pub type Element<'a, Message> =
      iced_widget::core::Element<'a, Message, iced_widget::Theme, MeuRenderer>;
  ```
- Removidos: `canvas`, `shader`, `svg`, `qr_code`, `markdown` e `lazy`.
- `image` (e `image::Viewer`) atrás da feature `image`.
- Widgets disponíveis: `button`, `checkbox`, `column`/`row`/`grid`/`stack`, `container`,
  `combo_box`, `float`, `keyed_column`, `mouse_area`, `pane_grid`, `pick_list`, `pin`,
  `progress_bar`, `radio`, `responsive`, `rule`, `scrollable`, `sensor`, `slider`,
  `vertical_slider`, `space`, `table`, `text`/`rich_text`, `text_input`, `text_editor`,
  `themer`, `toggler` e `tooltip`.

### `iced_runtime`
- Mantém só o `UserInterface` (layout, eventos e desenho).
- Novo trait **`Program`** (`update`/`view`/`theme`, síncrono) e driver **`Instance`**:
  - `queue_event`: aceita `Event::Touch` e atualiza o cursor (os widgets do iced usam a
    posição do cursor também para toque); o cursor é "esquecido" depois do `FingerLifted`;
  - `update`: processa eventos e mensagens;
  - `is_redraw_needed` / `next_redraw`: dizem quando redesenhar (para economizar CPU e
    energia, ou dormir até o próximo frame);
  - `redraw`: emite `RedrawRequested(now)` (animações, cursor piscando) e desenha;
  - `publish`: injeta mensagens vindas de timers, sensores, rede...;
  - `operate`: aplica operações de widget (ex.: focar um `text_input`).
- Removidos: `Task`, futures, subscriptions, janelas, clipboard do sistema e carregamento de fontes.

## Uso no ESP32-C2 (esboço)

```rust
#![no_std]
#![no_main]
extern crate alloc;

use iced_core::{clipboard, time::{self, Instant}};
use iced_runtime::{Instance, Program};

#[esp_hal::main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    esp_alloc::heap_allocator!(size: 96 * 1024);

    let mut renderer = /* futuro renderer embedded-graphics */;
    let mut instance = Instance::new(App::default(), iced_core::Size::new(320.0, 240.0));

    loop {
        let now = Instant::from_micros(
            esp_hal::time::Instant::now().duration_since_epoch().as_micros(),
        );
        time::set_now(now);

        // touch / botões / encoder -> iced_core::Event
        while let Some(event) = poll_input() {
            instance.queue_event(event);
        }

        instance.update(&mut renderer, &mut clipboard::Null);

        if instance.is_redraw_needed(now) {
            instance.redraw(now, &mut renderer, &mut clipboard::Null);
            renderer.flush(&mut display); // envia o framebuffer / regiões sujas
        }
    }
}
```

O `examples/smoke` mostra um app completo (slider, toggler, checkbox, progress bar,
botão) rodando com o renderer nulo. Ele linka para `riscv32imc-unknown-none-elf`
com cerca de **62 KB de `.text` + 19 KB de `.rodata`** em release (`opt-level = "s"`, LTO).

## Guia para o futuro renderer `embedded-graphics`

Um renderer precisa implementar:

1. **`iced_core::Renderer`**: `fill_quad` (retângulo com `Border`: raio, largura, cor; o `Shadow`
   pode ser ignorado), `start_layer`/`end_layer` (pilha de *clip rects*),
   `start_transformation`/`end_transformation` (na prática, só translação, usada pelo
   `scrollable`), `reset` e `allocate_image` (pode só chamar o callback com
   `Err(image::Error::Unsupported)`).
2. **`iced_core::text::Renderer`**: `type Font` (ex.: um wrapper de
   `&'static MonoFont`, ou o próprio `iced_core::Font` mapeado para fontes mono),
   `type Paragraph` (medição e layout com métricas monoespaçadas: `min_bounds`,
   `hit_test`, `grapheme_position`, quebra de linha), `type Editor` (se `type Font = iced_core::Font` e o
   `text_editor` não for usado, pode começar como `()`, que já implementa o trait),
   `fill_paragraph`, `fill_text` e as constantes de ícones (`CHECKMARK_ICON` e afins,
   que podem virar caracteres ASCII da fonte).
3. Opcional, **`iced_core::image::Renderer`** com a feature `image`: mapear
   `Handle::Raw { format: Rgb565Le, .. }` para `ImageRaw` do embedded-graphics, e
   `Handle::Bytes` para BMP/QOI (`tinybmp`/`tinyqoi`).

Recomendações para o ESP32-C2:
- **RAM**: um framebuffer RGB565 de 320×240 ocupa 150 KB. Prefira desenhar por
  faixas/tiles ou só nas regiões sujas, usando `DrawTarget::fill_contiguous` no display.
- **Float**: o layout do iced usa `f32` com soft-float. Converta para inteiros na
  fronteira do renderer e evite recalcular `view()` sem necessidade, usando
  `is_redraw_needed`.
- **Cores**: `Color` é `f32` linear 0..1. Converta uma vez para `Rgb565`, e considere um
  `Theme::custom` com poucas cores.
- Use `iced_core::Bytes::from_static(include_bytes!(..))` para não copiar assets da flash
  para a RAM.

## Desenvolvimento

```sh
# testes no host
cargo test --workspace --features iced_widget/image,iced_widget/advanced
cargo test --workspace --features iced_core/std

# checagem no alvo do ESP32-C2
cargo check -p iced_widget --target riscv32imc-unknown-none-elf --features image,advanced
cargo build -p smoke --release --target riscv32imc-unknown-none-elf
```

O `rust-toolchain.toml` já instala o alvo `riscv32imc-unknown-none-elf`. A CI
(`.github/workflows/ci.yml`) roda formatação, testes e o link bare-metal.

### Sincronizando com o upstream
As mudanças em relação ao upstream ficam isoladas a partir do commit de importação. Para
atualizar: importe a nova versão do upstream num branch, aplique o diff
`git diff 731c1f6 HEAD -- core widget runtime` e resolva os conflitos. O script de
regeneração das paletas e os testes ajudam a validar.

## Licença

MIT, como o iced. Veja [LICENSE](LICENSE).
