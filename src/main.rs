// =============================================================================
// Jrip - Extrator de Áudio para arquivos de vídeo
// =============================================================================
// Aplicação desktop construída com Iced.rs que permite navegar pelo sistema
// de arquivos, localizar arquivos de vídeo (.mkv, .mp4, etc.) e extrair
// o áudio usando ffmpeg.
//
// # Arquitetura
// - Segue o padrão Elm Architecture (Model-View-Update)
// - Estado centralizado em `AppState`
// - Mensagens tipadas em `Message`
// - Operações assíncronas via `Task::perform`
// - Design system interno para consistência visual
//
// # Estrutura de Módulos
// - models: Tipos de domínio (FileEntry, Popup, etc.)
// - state: Estado centralizado da aplicação
// - messages: Enum de mensagens/eventos
// - styles: Design system (cores, espaçamento, estilos)
// - services: Interação com ffmpeg e filesystem
// - components: Componentes de UI reutilizáveis
// =============================================================================

mod models;
mod state;
mod messages;
mod styles;
mod services;
mod components;

use iced::{Element, Task, window};
use iced::widget::{column, container, horizontal_rule};
use iced::Length;

use state::AppState;
use messages::Message;
use components::{header, popup, file_list};
use styles::spacing;

// =============================================================================
// FUNÇÃO PRINCIPAL
// =============================================================================

fn main() -> iced::Result {
    iced::application("Jrip - Extrator de Áudio", update, view)
        .theme(|_| iced::Theme::Light)
        .window_size((800.0, 600.0))
        .run()
}

// =============================================================================
// FUNÇÃO UPDATE
// =============================================================================

/// Processa mensagens e atualiza o estado da aplicação
/// 
/// Esta função segue o padrão Elm Architecture:
/// - Recebe o estado atual mutável e uma mensagem
/// - Modifica o estado conforme necessário
/// - Retorna uma Task para operações assíncronas ou Task::none()
/// 
/// # Regras de Arquitetura
/// - NENHUMA operação bloqueante deve ser executada aqui
/// - Operações de I/O usam Task::perform
/// - Toda mutação de estado é explícita e rastreável
fn update(state: &mut AppState, message: Message) -> Task<Message> {
    match message {
        // =====================================================================
        // Navegação
        // =====================================================================
        
        Message::NavigateTo(path) => {
            state.navigate_to(path);
            Task::none()
        }
        
        Message::NavigateUp => {
            state.navigate_up();
            Task::none()
        }
        
        Message::Refresh => {
            state.refresh();
            Task::none()
        }

        // =====================================================================
        // Extração de Áudio
        // =====================================================================
        
        Message::StartExtraction(path) => {
            // Verifica se ffmpeg está disponível
            if !state.ffmpeg_available {
                state.show_error("ffmpeg não encontrado. Por favor, instale o ffmpeg.");
                return Task::none();
            }

            // Marca o arquivo como em processamento
            state.set_processing(&path);

            // Executa a extração de forma assíncrona
            // Task::perform executa a future em uma thread separada
            // e envia o resultado como mensagem quando concluir
            let format = state.output_format;
            Task::perform(
                services::ffmpeg::extract_audio(path, format),
                Message::ExtractionCompleted,
            )
        }
        
        Message::ExtractionCompleted(result) => {
            if result.success {
                state.set_completed(&result.source_path);
                state.show_success(&result.message);
            } else {
                state.set_failed(&result.source_path);
                state.show_error(&result.message);
            }
            Task::none()
        }

        // =====================================================================
        // Interface do Usuário
        // =====================================================================
        
        Message::ClosePopup => {
            state.close_popup();
            Task::none()
        }
        
        Message::Exit => {
            window::get_latest().and_then(window::close)
        }
    }
}

// =============================================================================
// FUNÇÃO VIEW
// =============================================================================

/// Renderiza a interface do usuário baseada no estado atual
/// 
/// Esta função é pura: não modifica estado, apenas gera Elements.
/// Toda lógica pesada deve ser pré-computada no estado.
/// 
/// # Estrutura da UI
/// ```text
/// ┌─────────────────────────────────────────┐
/// │ Header (caminho + botões)               │
/// ├─────────────────────────────────────────┤
/// │ Popup (se houver feedback)              │
/// ├─────────────────────────────────────────┤
/// │ Lista de arquivos (scrollable)          │
/// │   - Diretórios                          │
/// │   - Arquivos de vídeo                   │
/// └─────────────────────────────────────────┘
/// ```
fn view(state: &AppState) -> Element<'_, Message> {
    // Monta o conteúdo principal
    let mut content = column![]
        .spacing(spacing::MD)
        .padding(spacing::CONTAINER_PADDING);

    // Header com caminho e botões
    content = content.push(header::header(
        state.current_directory_display(),
        !state.is_at_root(),
    ));

    // Linha separadora
    content = content.push(horizontal_rule(1));

    // Popup de feedback (se houver)
    if let Some(ref popup_data) = state.popup {
        content = content.push(popup::popup_view(popup_data));
    }

    // Aviso se ffmpeg não está disponível
    if !state.ffmpeg_available {
        content = content.push(ffmpeg_warning_view());
    }

    // Lista de arquivos
    content = content.push(
        file_list::file_list(&state.entries, &state.processing_states)
    );

    // Container principal
    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// Renderiza aviso de ffmpeg não disponível
fn ffmpeg_warning_view<'a>() -> Element<'a, Message> {
    use iced::widget::{container, row, text};
    use iced::Alignment;
    
    let content = row![
        text("⚠️").size(styles::font_sizes::LG),
        text("ffmpeg não encontrado. A extração de áudio não funcionará.")
            .size(styles::font_sizes::MD),
    ]
    .spacing(styles::spacing::MD)
    .align_y(Alignment::Center)
    .padding(styles::spacing::MD);

    container(content)
        .style(|_| iced::widget::container::Style {
            background: Some(iced::Background::Color(styles::palette::ERROR_BACKGROUND)),
            border: iced::Border {
                radius: styles::borders::RADIUS_MD.into(),
                width: styles::borders::WIDTH_DEFAULT,
                color: styles::palette::ERROR,
            },
            text_color: Some(styles::palette::ERROR),
            ..Default::default()
        })
        .width(Length::Fill)
        .into()
}
