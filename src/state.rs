// =============================================================================
// state.rs - Estado centralizado da aplicação
// =============================================================================
// Este módulo define o estado global da aplicação de forma clara e estruturada.
// Separa o estado lógico (dados) do estado visual (UI), permitindo fácil
// testabilidade e manutenção.
//
// # Decisão de Arquitetura
// - Estado imutável por padrão, mutação apenas através de mensagens
// - Tipos bem definidos em vez de primitivos genéricos
// - Estado de processamento por arquivo para feedback granular
// - Preparado para extensões futuras (seleção múltipla, configurações, etc.)
// =============================================================================

use std::collections::HashMap;
use std::path::PathBuf;

use crate::models::{FileEntry, Popup, ProcessingState};
use crate::services::ffmpeg::OutputFormat;
use crate::services::filesystem;

/// Estado principal da aplicação
/// 
/// Contém todo o estado necessário para renderizar a UI e processar eventos.
/// O estado é projetado para ser serializável, permitindo persistência futura.
#[derive(Debug)]
pub struct AppState {
    // =========================================================================
    // Estado de Navegação
    // =========================================================================
    
    /// Diretório atualmente sendo visualizado
    pub current_directory: PathBuf,
    
    /// Lista de entradas (diretórios e arquivos) no diretório atual
    pub entries: Vec<FileEntry>,
    
    // =========================================================================
    // Estado de Processamento
    // =========================================================================
    
    /// Estado de processamento por arquivo (chave = caminho do arquivo)
    /// Permite mostrar indicadores de progresso individuais
    pub processing_states: HashMap<PathBuf, ProcessingState>,
    
    /// Formato de saída selecionado para extração
    pub output_format: OutputFormat,
    
    // =========================================================================
    // Estado de UI / Feedback
    // =========================================================================
    
    /// Popup/toast atual para feedback ao usuário
    pub popup: Option<Popup>,
    
    /// Indica se o ffmpeg está disponível no sistema
    pub ffmpeg_available: bool,
}

impl AppState {
    /// Cria um novo estado da aplicação
    /// 
    /// Inicializa no diretório atual ou fallback para home/root
    pub fn new() -> Self {
        let current_directory = filesystem::get_initial_directory();
        let entries = filesystem::list_directory(&current_directory);
        let ffmpeg_available = crate::services::ffmpeg::is_ffmpeg_available();

        Self {
            current_directory,
            entries,
            processing_states: HashMap::new(),
            output_format: OutputFormat::default(),
            popup: None,
            ffmpeg_available,
        }
    }

    // =========================================================================
    // Métodos de Navegação
    // =========================================================================

    /// Navega para um novo diretório
    /// 
    /// Atualiza o diretório atual e recarrega a lista de arquivos.
    /// Se o diretório não for acessível, mantém o estado atual.
    pub fn navigate_to(&mut self, path: PathBuf) {
        if filesystem::is_accessible(&path) {
            self.current_directory = path;
            self.entries = filesystem::list_directory(&self.current_directory);
            // Limpa estados de processamento ao mudar de diretório
            self.processing_states.clear();
        } else {
            self.popup = Some(Popup::error(format!(
                "Não foi possível acessar: {}",
                path.display()
            )));
        }
    }

    /// Navega para o diretório pai
    pub fn navigate_up(&mut self) {
        let parent = filesystem::get_parent_directory(&self.current_directory);
        if parent != self.current_directory {
            self.navigate_to(parent);
        }
    }

    /// Recarrega a lista de arquivos do diretório atual
    pub fn refresh(&mut self) {
        self.entries = filesystem::list_directory(&self.current_directory);
    }

    // =========================================================================
    // Métodos de Processamento
    // =========================================================================

    /// Marca um arquivo como em processamento
    pub fn set_processing(&mut self, path: &PathBuf) {
        self.processing_states
            .insert(path.clone(), ProcessingState::Processing);
    }

    /// Marca um arquivo como processado com sucesso
    pub fn set_completed(&mut self, path: &PathBuf) {
        self.processing_states
            .insert(path.clone(), ProcessingState::Completed);
    }

    /// Marca um arquivo como falha no processamento
    pub fn set_failed(&mut self, path: &PathBuf) {
        self.processing_states
            .insert(path.clone(), ProcessingState::Failed);
    }

    /// Retorna o estado de processamento de um arquivo
    pub fn get_processing_state(&self, path: &PathBuf) -> ProcessingState {
        self.processing_states
            .get(path)
            .copied()
            .unwrap_or(ProcessingState::Idle)
    }

    /// Verifica se algum arquivo está sendo processado
    pub fn has_active_processing(&self) -> bool {
        self.processing_states
            .values()
            .any(|state| state.is_processing())
    }

    // =========================================================================
    // Métodos de UI
    // =========================================================================

    /// Exibe um popup de sucesso
    pub fn show_success(&mut self, message: impl Into<String>) {
        self.popup = Some(Popup::success(message));
    }

    /// Exibe um popup de erro
    pub fn show_error(&mut self, message: impl Into<String>) {
        self.popup = Some(Popup::error(message));
    }

    /// Exibe um popup informativo
    pub fn show_info(&mut self, message: impl Into<String>) {
        self.popup = Some(Popup::info(message));
    }

    /// Fecha o popup atual
    pub fn close_popup(&mut self) {
        self.popup = None;
    }

    /// Verifica se tem popup ativo
    pub fn has_popup(&self) -> bool {
        self.popup.is_some()
    }

    // =========================================================================
    // Métodos de Consulta
    // =========================================================================

    /// Retorna o nome do diretório atual para exibição
    pub fn current_directory_display(&self) -> String {
        self.current_directory
            .to_str()
            .unwrap_or("Diretório desconhecido")
            .to_string()
    }

    /// Verifica se está no diretório raiz
    pub fn is_at_root(&self) -> bool {
        self.current_directory.parent().is_none()
            || self.current_directory == filesystem::get_parent_directory(&self.current_directory)
    }

    /// Conta quantos arquivos de vídeo estão na lista
    pub fn video_file_count(&self) -> usize {
        self.entries.iter().filter(|e| e.is_video_file()).count()
    }

    /// Conta quantos diretórios estão na lista
    pub fn directory_count(&self) -> usize {
        self.entries.iter().filter(|e| e.is_directory()).count()
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_processing_state_transitions() {
        let mut state = AppState::new();
        let path = PathBuf::from("/test/video.mkv");

        assert_eq!(state.get_processing_state(&path), ProcessingState::Idle);

        state.set_processing(&path);
        assert_eq!(state.get_processing_state(&path), ProcessingState::Processing);
        assert!(state.has_active_processing());

        state.set_completed(&path);
        assert_eq!(state.get_processing_state(&path), ProcessingState::Completed);
        assert!(!state.has_active_processing());
    }

    #[test]
    fn test_popup_operations() {
        let mut state = AppState::new();

        assert!(!state.has_popup());

        state.show_success("Test");
        assert!(state.has_popup());

        state.close_popup();
        assert!(!state.has_popup());
    }
}
