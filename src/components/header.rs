// =============================================================================
// components/header.rs - Componente de cabeçalho da aplicação
// =============================================================================
// Este componente renderiza o cabeçalho com o caminho atual e botões de ação.
// =============================================================================

use iced::{
    Alignment, Element, Length,
    widget::{button, row, text},
};

use crate::messages::Message;
use crate::styles::{self, font_sizes, spacing};

/// Renderiza o cabeçalho da aplicação
/// 
/// Contém:
/// - Caminho do diretório atual
/// - Botão "Subir" para navegar ao diretório pai
/// - Botão "Sair" para fechar a aplicação
/// 
/// # Argumentos
/// * `current_path` - Caminho do diretório atual para exibição (owned)
/// * `can_go_up` - Se true, o botão "Subir" está habilitado
pub fn header(current_path: String, can_go_up: bool) -> Element<'static, Message> {
    let path_text = text(current_path)
        .size(font_sizes::XL);

    let up_button = {
        let btn = button(text("⬆ Subir").size(font_sizes::MD))
            .padding([spacing::SM, spacing::MD])
            .style(styles::secondary_button);
        
        if can_go_up {
            btn.on_press(Message::NavigateUp)
        } else {
            btn
        }
    };

    let refresh_button = button(text("↻").size(font_sizes::LG))
        .padding([spacing::SM, spacing::MD])
        .style(styles::secondary_button)
        .on_press(Message::Refresh);

    let exit_button = button(text("✕ Sair").size(font_sizes::MD))
        .padding([spacing::SM, spacing::MD])
        .style(styles::secondary_button)
        .on_press(Message::Exit);

    row![
        path_text,
        iced::widget::horizontal_space(),
        up_button,
        refresh_button,
        exit_button,
    ]
    .spacing(spacing::MD)
    .align_y(Alignment::Center)
    .width(Length::Fill)
    .into()
}
