// =============================================================================
// components/popup.rs - Componente de popup/toast para feedback
// =============================================================================
// Este componente renderiza popups tipados com estilos diferentes baseados
// no tipo de mensagem (sucesso, erro, info).
// =============================================================================

use iced::{
    Alignment, Element, Length,
    widget::{button, container, row, text},
};

use crate::messages::Message;
use crate::models::Popup;
use crate::styles::{self, font_sizes, spacing};

/// Renderiza um popup de feedback
/// 
/// O estilo visual é determinado automaticamente pelo tipo de popup:
/// - Success: fundo verde claro, texto verde escuro
/// - Error: fundo vermelho claro, texto vermelho escuro
/// - Info: fundo azul claro, texto azul escuro
/// 
/// # Argumentos
/// * `popup` - O popup a ser renderizado
pub fn popup_view<'a>(popup: &'a Popup) -> Element<'a, Message> {
    let icon = match popup {
        Popup::Success(_) => "✓",
        Popup::Error(_) => "✗",
        Popup::Info(_) => "ℹ",
    };

    let content = row![
        text(icon).size(font_sizes::LG),
        text(popup.message()).size(font_sizes::MD),
        iced::widget::horizontal_space(),
        button(text("✕").size(font_sizes::SM))
            .padding([spacing::XS, spacing::SM])
            .style(styles::secondary_button)
            .on_press(Message::ClosePopup),
    ]
    .spacing(spacing::MD)
    .align_y(Alignment::Center)
    .width(Length::Fill)
    .padding(spacing::MD);

    container(content)
        .style(move |_theme| styles::popup_container_style(popup))
        .width(Length::Fill)
        .into()
}
