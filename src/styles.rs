// =============================================================================
// styles.rs - Design System centralizado da aplicação
// =============================================================================
// Este módulo implementa um design system interno que centraliza todas as
// decisões de estilo visual. Evita duplicação de estilos inline e garante
// consistência visual em toda a aplicação.
//
// # Arquitetura
// - `palette`: Cores da aplicação (facilita implementação de tema escuro)
// - `spacing`: Valores de espaçamento padronizados
// - `borders`: Configurações de borda e raio
// - `shadows`: Sombras para elevação visual
// - `buttons`: Estilos de botão reutilizáveis
// =============================================================================

use iced::{Background, Border, Color, widget::button};

use crate::models::Popup;

// =============================================================================
// PALETA DE CORES
// =============================================================================

/// Paleta de cores do tema claro (estilo macOS-like)
/// 
/// # Extensibilidade
/// Para implementar tema escuro, basta criar um `DarkPalette` com a mesma
/// interface e selecionar dinamicamente com base nas preferências do usuário
pub mod palette {
    use iced::Color;

    // Cores primárias
    pub const PRIMARY: Color = Color::from_rgb(0.0, 0.48, 1.0);
    pub const PRIMARY_HOVER: Color = Color::from_rgb(0.1, 0.5, 1.0);
    pub const PRIMARY_PRESSED: Color = Color::from_rgb(0.0, 0.4, 0.9);

    // Cores de fundo
    pub const BACKGROUND: Color = Color::WHITE;
    pub const BACKGROUND_HOVER: Color = Color::from_rgb(0.98, 0.98, 0.98);
    pub const BACKGROUND_PRESSED: Color = Color::from_rgb(0.95, 0.95, 0.95);
    pub const BACKGROUND_SUBTLE: Color = Color::from_rgba(0.0, 0.0, 0.0, 0.05);

    // Cores de texto
    pub const TEXT_PRIMARY: Color = Color::BLACK;
    pub const TEXT_SECONDARY: Color = Color::from_rgb(0.5, 0.5, 0.5);
    pub const TEXT_ON_PRIMARY: Color = Color::WHITE;
    pub const TEXT_DISABLED: Color = Color::from_rgb(0.7, 0.7, 0.7);

    // Cores de borda
    pub const BORDER_DEFAULT: Color = Color::from_rgb(0.85, 0.85, 0.85);
    pub const BORDER_HOVER: Color = Color::from_rgb(0.8, 0.8, 0.8);

    // Cores de feedback
    pub const SUCCESS: Color = Color::from_rgb(0.2, 0.7, 0.3);
    pub const SUCCESS_BACKGROUND: Color = Color::from_rgb(0.9, 0.98, 0.9);
    pub const ERROR: Color = Color::from_rgb(0.9, 0.2, 0.2);
    pub const ERROR_BACKGROUND: Color = Color::from_rgb(0.98, 0.9, 0.9);
    pub const INFO: Color = Color::from_rgb(0.2, 0.5, 0.8);
    pub const INFO_BACKGROUND: Color = Color::from_rgb(0.9, 0.95, 0.98);

    // Cores de estado
    pub const PROCESSING: Color = Color::from_rgb(0.9, 0.6, 0.1);
    pub const DISABLED_BACKGROUND: Color = Color::from_rgb(0.9, 0.9, 0.9);
}

// =============================================================================
// ESPAÇAMENTO
// =============================================================================

/// Valores de espaçamento padronizados seguindo escala de 4px
pub mod spacing {
    pub const NONE: u16 = 0;
    pub const XS: u16 = 4;
    pub const SM: u16 = 8;
    pub const MD: u16 = 12;
    pub const LG: u16 = 16;
    pub const XL: u16 = 20;
    pub const XXL: u16 = 24;
    
    /// Padding padrão para containers
    pub const CONTAINER_PADDING: u16 = 20;
    
    /// Espaçamento entre itens de lista
    pub const LIST_ITEM_SPACING: u16 = 4;
}

// =============================================================================
// BORDAS
// =============================================================================

/// Configurações de borda padronizadas
pub mod borders {
    /// Raio de borda padrão para botões e cards (valores f32)
    pub const RADIUS_SM: f32 = 4.0;
    pub const RADIUS_MD: f32 = 6.0;
    pub const RADIUS_LG: f32 = 8.0;
    pub const RADIUS_XL: f32 = 12.0;

    /// Largura de borda padrão
    pub const WIDTH_DEFAULT: f32 = 1.0;
    pub const WIDTH_NONE: f32 = 0.0;
}

// =============================================================================
// SOMBRAS
// =============================================================================

/// Sombras para criar hierarquia visual
pub mod shadows {
    use iced::{Color, Shadow, Vector};

    /// Sombra sutil para botões
    pub const BUTTON: Shadow = Shadow {
        color: Color::from_rgba(0.0, 0.0, 0.0, 0.05),
        offset: Vector::new(0.0, 1.0),
        blur_radius: 2.0,
    };

    /// Sombra para elementos elevados (cards, popups)
    pub const ELEVATED: Shadow = Shadow {
        color: Color::from_rgba(0.0, 0.0, 0.0, 0.1),
        offset: Vector::new(0.0, 2.0),
        blur_radius: 4.0,
    };

    /// Sem sombra
    pub const NONE: Shadow = Shadow {
        color: Color::TRANSPARENT,
        offset: Vector::new(0.0, 0.0),
        blur_radius: 0.0,
    };
}

// =============================================================================
// TAMANHOS DE FONTE
// =============================================================================

/// Tamanhos de fonte padronizados
pub mod font_sizes {
    pub const XS: u16 = 10;
    pub const SM: u16 = 12;
    pub const MD: u16 = 14;
    pub const LG: u16 = 16;
    pub const XL: u16 = 20;
    pub const XXL: u16 = 24;
}

// =============================================================================
// ESTILOS DE BOTÃO
// =============================================================================

/// Estilo de botão secundário (estilo macOS-like)
/// Fundo branco com borda sutil e sombra leve
pub fn secondary_button(_theme: &iced::Theme, status: button::Status) -> button::Style {
    let base = button::Style {
        background: Some(Background::Color(palette::BACKGROUND)),
        text_color: palette::TEXT_PRIMARY,
        border: Border {
            radius: borders::RADIUS_MD.into(),
            width: borders::WIDTH_DEFAULT,
            color: palette::BORDER_DEFAULT,
        },
        shadow: shadows::BUTTON,
    };

    match status {
        button::Status::Hovered => button::Style {
            background: Some(Background::Color(palette::BACKGROUND_HOVER)),
            border: Border {
                color: palette::BORDER_HOVER,
                ..base.border
            },
            ..base
        },
        button::Status::Pressed => button::Style {
            background: Some(Background::Color(palette::BACKGROUND_PRESSED)),
            ..base
        },
        button::Status::Disabled => button::Style {
            background: Some(Background::Color(palette::DISABLED_BACKGROUND)),
            text_color: palette::TEXT_DISABLED,
            ..base
        },
        _ => base,
    }
}

/// Estilo de botão primário (ação principal)
/// Fundo azul com texto branco
pub fn primary_button(_theme: &iced::Theme, status: button::Status) -> button::Style {
    let base = button::Style {
        background: Some(Background::Color(palette::PRIMARY)),
        text_color: palette::TEXT_ON_PRIMARY,
        border: Border {
            radius: borders::RADIUS_MD.into(),
            ..Border::default()
        },
        shadow: shadows::NONE,
    };

    match status {
        button::Status::Hovered => button::Style {
            background: Some(Background::Color(palette::PRIMARY_HOVER)),
            ..base
        },
        button::Status::Pressed => button::Style {
            background: Some(Background::Color(palette::PRIMARY_PRESSED)),
            ..base
        },
        button::Status::Disabled => button::Style {
            background: Some(Background::Color(palette::DISABLED_BACKGROUND)),
            text_color: palette::TEXT_DISABLED,
            ..base
        },
        _ => base,
    }
}

/// Estilo de botão para itens de diretório
/// Transparente por padrão, com hover sutil
pub fn directory_button(_theme: &iced::Theme, status: button::Status) -> button::Style {
    match status {
        button::Status::Hovered => button::Style {
            background: Some(Background::Color(palette::BACKGROUND_SUBTLE)),
            text_color: palette::TEXT_PRIMARY,
            border: Border {
                radius: borders::RADIUS_MD.into(),
                ..Border::default()
            },
            shadow: shadows::NONE,
        },
        _ => button::Style {
            background: None,
            text_color: palette::TEXT_PRIMARY,
            border: Border::default(),
            shadow: shadows::NONE,
        },
    }
}

/// Estilo de botão de processamento (durante extração)
pub fn processing_button(_theme: &iced::Theme, _status: button::Status) -> button::Style {
    button::Style {
        background: Some(Background::Color(palette::PROCESSING)),
        text_color: palette::TEXT_ON_PRIMARY,
        border: Border {
            radius: borders::RADIUS_MD.into(),
            ..Border::default()
        },
        shadow: shadows::NONE,
    }
}

/// Estilo de botão de sucesso (extração concluída)
pub fn success_button(_theme: &iced::Theme, _status: button::Status) -> button::Style {
    button::Style {
        background: Some(Background::Color(palette::SUCCESS)),
        text_color: palette::TEXT_ON_PRIMARY,
        border: Border {
            radius: borders::RADIUS_MD.into(),
            ..Border::default()
        },
        shadow: shadows::NONE,
    }
}

// =============================================================================
// ESTILOS DE POPUP
// =============================================================================

/// Retorna a cor de fundo apropriada para cada tipo de popup
pub fn popup_background_color(popup: &Popup) -> Color {
    match popup {
        Popup::Success(_) => palette::SUCCESS_BACKGROUND,
        Popup::Error(_) => palette::ERROR_BACKGROUND,
        Popup::Info(_) => palette::INFO_BACKGROUND,
    }
}

/// Retorna a cor de texto apropriada para cada tipo de popup
pub fn popup_text_color(popup: &Popup) -> Color {
    match popup {
        Popup::Success(_) => palette::SUCCESS,
        Popup::Error(_) => palette::ERROR,
        Popup::Info(_) => palette::INFO,
    }
}

/// Cria um estilo de container para popup baseado no tipo
pub fn popup_container_style(popup: &Popup) -> iced::widget::container::Style {
    iced::widget::container::Style {
        background: Some(Background::Color(popup_background_color(popup))),
        border: Border {
            radius: borders::RADIUS_MD.into(),
            width: borders::WIDTH_DEFAULT,
            color: popup_text_color(popup),
        },
        text_color: Some(popup_text_color(popup)),
        shadow: shadows::ELEVATED,
    }
}
