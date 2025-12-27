// =============================================================================
// messages.rs - Definição de mensagens da aplicação
// =============================================================================
// Este módulo define todas as mensagens (eventos) que podem ocorrer na
// aplicação. Segue o padrão Elm Architecture usado pelo Iced, onde todas
// as mutações de estado são iniciadas por mensagens.
//
// # Decisão de Arquitetura
// - Mensagens são enums imutáveis e clonable
// - Cada variante representa uma ação específica do usuário ou sistema
// - Mensagens são processadas na função update de forma centralizada
// - Facilita debugging, logging e replay de ações
// =============================================================================

use std::path::PathBuf;

use crate::models::ExtractionResult;

/// Mensagens da aplicação
/// 
/// Cada variante representa uma ação que pode modificar o estado da aplicação.
/// As mensagens são categorizadas por domínio para melhor organização.
#[derive(Debug, Clone)]
pub enum Message {
    // =========================================================================
    // Navegação
    // =========================================================================
    
    /// Navega para um diretório específico
    NavigateTo(PathBuf),
    
    /// Navega para o diretório pai
    NavigateUp,
    
    /// Recarrega o diretório atual
    Refresh,

    // =========================================================================
    // Extração de Áudio
    // =========================================================================
    
    /// Inicia extração de áudio de um arquivo
    StartExtraction(PathBuf),
    
    /// Recebe o resultado de uma extração de áudio (evento assíncrono)
    ExtractionCompleted(ExtractionResult),

    // =========================================================================
    // Interface do Usuário
    // =========================================================================
    
    /// Fecha o popup atual
    ClosePopup,
    
    /// Fecha a aplicação
    Exit,
}

impl Message {
    /// Cria uma mensagem de navegação para um caminho
    pub fn navigate(path: PathBuf) -> Self {
        Message::NavigateTo(path)
    }

    /// Cria uma mensagem para iniciar extração
    pub fn extract(path: PathBuf) -> Self {
        Message::StartExtraction(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_message_creation() {
        let path = PathBuf::from("/test");
        let msg = Message::navigate(path.clone());
        
        match msg {
            Message::NavigateTo(p) => assert_eq!(p, path),
            _ => panic!("Wrong message type"),
        }
    }
}
