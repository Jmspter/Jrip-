// =============================================================================
// models.rs - Definição de tipos de domínio da aplicação
// =============================================================================
// Este módulo contém as estruturas de dados que representam o domínio do
// aplicativo. Todas as structs são bem tipadas, evitando tuplas genéricas
// e permitindo extensão futura (ex: metadados de arquivo, tamanho, data).
// =============================================================================

use std::path::PathBuf;

/// Representa uma entrada no sistema de arquivos (diretório ou arquivo .mkv)
/// 
/// # Decisão de Arquitetura
/// Usar uma struct nomeada em vez de `(String, bool)` permite:
/// - Código mais legível e auto-documentado
/// - Extensão fácil para novos campos (tamanho, data de modificação, ícone)
/// - Pattern matching mais claro e seguro
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileEntry {
    /// Nome do arquivo ou diretório (sem o caminho completo)
    pub name: String,
    /// Caminho completo no sistema de arquivos
    pub full_path: PathBuf,
    /// Tipo da entrada (diretório ou arquivo)
    pub entry_type: EntryType,
}

impl FileEntry {
    /// Cria uma nova entrada de arquivo
    pub fn new(name: String, full_path: PathBuf, entry_type: EntryType) -> Self {
        Self {
            name,
            full_path,
            entry_type,
        }
    }

    /// Verifica se a entrada é um diretório
    pub fn is_directory(&self) -> bool {
        matches!(self.entry_type, EntryType::Directory)
    }

    /// Verifica se a entrada é um arquivo de vídeo
    pub fn is_video_file(&self) -> bool {
        matches!(self.entry_type, EntryType::VideoFile)
    }
}

/// Tipo de entrada no sistema de arquivos
/// 
/// # Extensibilidade
/// Novos tipos podem ser adicionados facilmente (ex: AudioFile, ImageFile)
/// sem quebrar código existente
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryType {
    Directory,
    VideoFile,
}

/// Estado de processamento de um arquivo
/// 
/// Usado para controlar a UI durante operações assíncronas,
/// desabilitando botões e mostrando indicadores de progresso
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProcessingState {
    #[default]
    Idle,
    /// Arquivo está sendo processado pelo ffmpeg
    Processing,
    /// Processamento concluído com sucesso
    Completed,
    /// Processamento falhou
    Failed,
}

impl ProcessingState {
    /// Verifica se está em processamento ativo
    pub fn is_processing(&self) -> bool {
        matches!(self, ProcessingState::Processing)
    }
}

/// Tipos de popup/toast para feedback ao usuário
/// 
/// # Decisão de Arquitetura
/// Usar um enum tipado permite:
/// - Estilização diferente por tipo de mensagem
/// - Comportamentos específicos (auto-dismiss para sucesso, etc.)
/// - Fácil adição de novos tipos (Warning, Loading, etc.)
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Popup {
    /// Mensagem informativa de sucesso
    Success(String),
    /// Mensagem de erro
    Error(String),
    /// Mensagem informativa neutra
    Info(String),
}

impl Popup {
    /// Retorna a mensagem contida no popup
    pub fn message(&self) -> &str {
        match self {
            Popup::Success(msg) | Popup::Error(msg) | Popup::Info(msg) => msg,
        }
    }

    /// Cria um popup de sucesso
    pub fn success(message: impl Into<String>) -> Self {
        Popup::Success(message.into())
    }

    /// Cria um popup de erro
    pub fn error(message: impl Into<String>) -> Self {
        Popup::Error(message.into())
    }

    /// Cria um popup informativo
    pub fn info(message: impl Into<String>) -> Self {
        Popup::Info(message.into())
    }
}

/// Resultado de uma operação de extração de áudio
/// 
/// Encapsula o resultado da operação assíncrona do ffmpeg,
/// permitindo tratamento adequado na função update
#[derive(Debug, Clone)]
pub struct ExtractionResult {
    /// Caminho do arquivo fonte
    pub source_path: PathBuf,
    /// Caminho do arquivo de saída (se sucesso)
    pub output_path: Option<PathBuf>,
    /// Indica se a operação foi bem sucedida
    pub success: bool,
    /// Mensagem descritiva do resultado
    pub message: String,
}

impl ExtractionResult {
    /// Cria um resultado de sucesso
    pub fn success(source_path: PathBuf, output_path: PathBuf) -> Self {
        Self {
            source_path,
            output_path: Some(output_path),
            success: true,
            message: String::from("Áudio extraído com sucesso!"),
        }
    }

    /// Cria um resultado de falha
    pub fn failure(source_path: PathBuf, error_message: impl Into<String>) -> Self {
        Self {
            source_path,
            output_path: None,
            success: false,
            message: error_message.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_entry_is_directory() {
        let dir = FileEntry::new(
            "test".to_string(),
            PathBuf::from("/test"),
            EntryType::Directory,
        );
        assert!(dir.is_directory());
        assert!(!dir.is_video_file());
    }

    #[test]
    fn test_popup_message() {
        let popup = Popup::success("Test message");
        assert_eq!(popup.message(), "Test message");
    }
}
