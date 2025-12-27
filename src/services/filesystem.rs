// =============================================================================
// services/filesystem.rs - Serviço de navegação no sistema de arquivos
// =============================================================================
// Este módulo encapsula toda a lógica de interação com o sistema de arquivos.
// Fornece uma API limpa para listar diretórios e filtrar arquivos de vídeo.
//
// # Decisão de Arquitetura
// - Tratamento de erros explícito, sem unwrap() ou panic!()
// - Retorna tipos bem definidos (FileEntry) em vez de tuplas
// - Filtragem configurável de extensões de arquivo
// - Ordenação consistente (diretórios primeiro, depois arquivos)
// =============================================================================

use std::fs;
use std::path::PathBuf;

use crate::models::{EntryType, FileEntry};

/// Extensões de arquivo de vídeo suportadas
/// 
/// # Extensibilidade
/// Adicione novas extensões aqui para suportar mais formatos
const VIDEO_EXTENSIONS: &[&str] = &["mkv", "mp4", "avi", "mov", "wmv", "flv", "webm"];

/// Lista o conteúdo de um diretório, retornando apenas diretórios e arquivos de vídeo
/// 
/// # Comportamento
/// - Ignora arquivos ocultos (que começam com '.')
/// - Ordena diretórios primeiro, depois arquivos
/// - Ambos são ordenados alfabeticamente dentro de suas categorias
/// - Ignora entradas com erros de leitura silenciosamente
/// 
/// # Argumentos
/// * `path` - Caminho do diretório a ser listado
/// 
/// # Retorno
/// Vetor de `FileEntry` contendo diretórios e arquivos de vídeo encontrados
pub fn list_directory(path: &PathBuf) -> Vec<FileEntry> {
    let mut directories = Vec::new();
    let mut video_files = Vec::new();

    let read_dir = match fs::read_dir(path) {
        Ok(rd) => rd,
        Err(e) => {
            eprintln!("Erro ao ler diretório {:?}: {}", path, e);
            return Vec::new();
        }
    };

    for entry_result in read_dir {
        let entry = match entry_result {
            Ok(e) => e,
            Err(_) => continue, // Ignora entradas com erro
        };

        let name = match entry.file_name().to_str() {
            Some(n) => n.to_string(),
            None => continue, // Ignora nomes não-UTF8
        };

        // Ignora arquivos ocultos
        if name.starts_with('.') {
            continue;
        }

        let full_path = entry.path();

        if full_path.is_dir() {
            directories.push(FileEntry::new(
                name,
                full_path,
                EntryType::Directory,
            ));
        } else if is_video_file(&name) {
            video_files.push(FileEntry::new(
                name,
                full_path,
                EntryType::VideoFile,
            ));
        }
    }

    // Ordena alfabeticamente (case-insensitive)
    directories.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    video_files.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

    // Diretórios primeiro, depois arquivos
    directories.extend(video_files);
    directories
}

/// Verifica se um nome de arquivo é um arquivo de vídeo suportado
fn is_video_file(filename: &str) -> bool {
    let lowercase = filename.to_lowercase();
    VIDEO_EXTENSIONS
        .iter()
        .any(|ext| lowercase.ends_with(&format!(".{}", ext)))
}

/// Retorna o diretório pai, ou o próprio diretório se for a raiz
/// 
/// # Comportamento
/// Se o caminho não tiver pai (ex: "/"), retorna o próprio caminho.
/// Isso evita erros de navegação na raiz do sistema de arquivos.
pub fn get_parent_directory(path: &PathBuf) -> PathBuf {
    path.parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| path.clone())
}

/// Retorna o diretório inicial da aplicação
/// 
/// Tenta usar o diretório atual do processo.
/// Em caso de erro, retorna o diretório home do usuário ou "/" como fallback.
pub fn get_initial_directory() -> PathBuf {
    std::env::current_dir()
        .or_else(|_| {
            std::env::var("HOME")
                .map(PathBuf::from)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::NotFound, e))
        })
        .unwrap_or_else(|_| PathBuf::from("/"))
}

/// Verifica se um caminho é acessível para leitura
pub fn is_accessible(path: &PathBuf) -> bool {
    fs::read_dir(path).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_video_file() {
        assert!(is_video_file("movie.mkv"));
        assert!(is_video_file("MOVIE.MKV"));
        assert!(is_video_file("video.mp4"));
        assert!(!is_video_file("document.pdf"));
        assert!(!is_video_file("audio.mp3"));
    }

    #[test]
    fn test_get_parent_directory() {
        let path = PathBuf::from("/home/user/videos");
        let parent = get_parent_directory(&path);
        assert_eq!(parent, PathBuf::from("/home/user"));
    }

    #[test]
    fn test_get_parent_of_root() {
        let root = PathBuf::from("/");
        let parent = get_parent_directory(&root);
        assert_eq!(parent, PathBuf::from("/"));
    }
}
