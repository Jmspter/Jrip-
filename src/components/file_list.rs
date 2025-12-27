// =============================================================================
// components/file_list.rs - Componente de lista de arquivos
// =============================================================================
// Este componente renderiza a lista de diretórios e arquivos de vídeo.
// Suporta estados de processamento individual por arquivo.
// =============================================================================

use std::collections::HashMap;
use std::path::PathBuf;

use iced::{
    Alignment, Element, Length,
    widget::{button, column, row, scrollable, text},
};

use crate::messages::Message;
use crate::models::{FileEntry, ProcessingState};
use crate::styles::{self, font_sizes, spacing};

/// Renderiza a lista completa de arquivos e diretórios
/// 
/// # Argumentos
/// * `entries` - Lista de entradas a serem renderizadas
/// * `processing_states` - Mapa de estados de processamento por arquivo
pub fn file_list<'a>(
    entries: &'a [FileEntry],
    processing_states: &'a HashMap<PathBuf, ProcessingState>,
) -> Element<'a, Message> {
    let mut list = column![].spacing(spacing::LIST_ITEM_SPACING);

    if entries.is_empty() {
        list = list.push(empty_state());
    } else {
        for entry in entries {
            let processing_state = processing_states
                .get(&entry.full_path)
                .copied()
                .unwrap_or(ProcessingState::Idle);
            
            list = list.push(file_entry_row(entry, processing_state));
        }
    }

    scrollable(list)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// Renderiza uma linha para uma entrada (diretório ou arquivo)
fn file_entry_row<'a>(entry: &'a FileEntry, processing_state: ProcessingState) -> Element<'a, Message> {
    if entry.is_directory() {
        directory_row(entry)
    } else {
        video_file_row(entry, processing_state)
    }
}

/// Renderiza uma linha para um diretório
fn directory_row<'a>(entry: &'a FileEntry) -> Element<'a, Message> {
    button(
        row![
            text("📁").size(font_sizes::LG),
            text(&entry.name).size(font_sizes::MD),
        ]
        .spacing(spacing::SM)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding(spacing::SM)
    .style(styles::directory_button)
    .on_press(Message::NavigateTo(entry.full_path.clone()))
    .into()
}

/// Renderiza uma linha para um arquivo de vídeo
fn video_file_row<'a>(entry: &'a FileEntry, processing_state: ProcessingState) -> Element<'a, Message> {
    let file_info = row![
        text("🎬").size(font_sizes::LG),
        text(&entry.name).size(font_sizes::MD),
    ]
    .spacing(spacing::SM)
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let action_button = extraction_button(entry, processing_state);

    row![file_info, action_button]
        .spacing(spacing::MD)
        .align_y(Alignment::Center)
        .padding(spacing::SM)
        .into()
}

/// Renderiza o botão de extração com estado apropriado
fn extraction_button<'a>(entry: &'a FileEntry, processing_state: ProcessingState) -> Element<'a, Message> {
    match processing_state {
        ProcessingState::Idle => {
            button(text("🎵 Extrair").size(font_sizes::SM))
                .padding([spacing::XS, spacing::MD])
                .style(styles::primary_button)
                .on_press(Message::StartExtraction(entry.full_path.clone()))
                .into()
        }
        ProcessingState::Processing => {
            button(text("⏳ Processando...").size(font_sizes::SM))
                .padding([spacing::XS, spacing::MD])
                .style(styles::processing_button)
                .into() // Sem on_press = desabilitado
        }
        ProcessingState::Completed => {
            button(text("✓ Concluído").size(font_sizes::SM))
                .padding([spacing::XS, spacing::MD])
                .style(styles::success_button)
                .on_press(Message::StartExtraction(entry.full_path.clone()))
                .into()
        }
        ProcessingState::Failed => {
            button(text("↻ Tentar novamente").size(font_sizes::SM))
                .padding([spacing::XS, spacing::MD])
                .style(styles::primary_button)
                .on_press(Message::StartExtraction(entry.full_path.clone()))
                .into()
        }
    }
}

/// Renderiza o estado vazio quando não há arquivos
fn empty_state<'a>() -> Element<'a, Message> {
    let content = column![
        text("📂").size(48),
        text("Nenhum arquivo de vídeo encontrado").size(font_sizes::LG),
        text("Navegue para uma pasta com arquivos .mkv, .mp4, etc.")
            .size(font_sizes::MD)
            .color(crate::styles::palette::TEXT_SECONDARY),
    ]
    .spacing(spacing::MD)
    .align_x(Alignment::Center)
    .width(Length::Fill)
    .padding(spacing::XXL);

    content.into()
}
