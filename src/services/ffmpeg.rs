// =============================================================================
// services/ffmpeg.rs - Serviço de extração de áudio com ffmpeg
// =============================================================================
// Este módulo encapsula toda a lógica de interação com o ffmpeg.
// As operações são projetadas para serem executadas de forma assíncrona
// usando Task::perform do Iced, garantindo que a UI nunca congele.
//
// # Decisão de Arquitetura
// - Nenhuma dependência de runtime externo (tokio::spawn, etc.)
// - Funções retornam tipos que podem ser usados com Task::perform
// - Tratamento de erros explícito, sem unwrap()
// - Suporte futuro para diferentes formatos de saída
// =============================================================================

use std::path::PathBuf;
use std::process::Command;

use crate::models::ExtractionResult;

/// Formato de saída suportado para extração de áudio
/// 
/// # Extensibilidade
/// Novos formatos podem ser adicionados aqui sem quebrar código existente
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OutputFormat {
    #[default]
    Mp3,
    Aac,
    Flac,
    Wav,
    Ogg,
}

impl OutputFormat {
    /// Retorna a extensão do arquivo para o formato
    pub fn extension(&self) -> &'static str {
        match self {
            OutputFormat::Mp3 => "mp3",
            OutputFormat::Aac => "aac",
            OutputFormat::Flac => "flac",
            OutputFormat::Wav => "wav",
            OutputFormat::Ogg => "ogg",
        }
    }

    /// Retorna os argumentos do ffmpeg para o codec de áudio
    pub fn codec_args(&self) -> Vec<&'static str> {
        match self {
            OutputFormat::Mp3 => vec!["-acodec", "libmp3lame", "-q:a", "2"],
            OutputFormat::Aac => vec!["-acodec", "aac", "-b:a", "192k"],
            OutputFormat::Flac => vec!["-acodec", "flac"],
            OutputFormat::Wav => vec!["-acodec", "pcm_s16le"],
            OutputFormat::Ogg => vec!["-acodec", "libvorbis", "-q:a", "5"],
        }
    }
}

/// Gera o caminho de saída baseado no arquivo de entrada
/// 
/// O arquivo de saída terá o mesmo nome do arquivo de entrada,
/// mas com a extensão do formato escolhido, no mesmo diretório.
fn generate_output_path(input_path: &PathBuf, format: OutputFormat) -> Option<PathBuf> {
    let parent = input_path.parent()?;
    let stem = input_path.file_stem()?.to_str()?;
    
    let mut output = parent.to_path_buf();
    output.push(format!("{}.{}", stem, format.extension()));
    
    Some(output)
}

/// Extrai áudio de um arquivo de vídeo usando ffmpeg
/// 
/// Esta função é projetada para ser usada com `Task::perform`:
/// ```ignore
/// Task::perform(
///     extract_audio(path, format),
///     Message::ExtractionCompleted
/// )
/// ```
/// 
/// # Argumentos
/// * `input_path` - Caminho do arquivo de vídeo fonte
/// * `format` - Formato de saída desejado
/// 
/// # Retorno
/// Retorna um `ExtractionResult` indicando sucesso ou falha da operação
pub async fn extract_audio(input_path: PathBuf, format: OutputFormat) -> ExtractionResult {
    // Gera o caminho de saída
    let output_path = match generate_output_path(&input_path, format) {
        Some(path) => path,
        None => {
            return ExtractionResult::failure(
                input_path,
                "Não foi possível determinar o caminho de saída",
            );
        }
    };

    // Converte os caminhos para strings
    let input_str = match input_path.to_str() {
        Some(s) => s.to_string(),
        None => {
            return ExtractionResult::failure(
                input_path,
                "Caminho do arquivo contém caracteres inválidos",
            );
        }
    };

    let output_str = match output_path.to_str() {
        Some(s) => s.to_string(),
        None => {
            return ExtractionResult::failure(
                input_path,
                "Caminho de saída contém caracteres inválidos",
            );
        }
    };

    // Constrói os argumentos do ffmpeg
    let mut args = vec![
        "-i".to_string(),
        input_str,
        "-vn".to_string(), // Remove vídeo
        "-y".to_string(),  // Sobrescreve sem perguntar
    ];

    // Adiciona argumentos específicos do codec
    for arg in format.codec_args() {
        args.push(arg.to_string());
    }

    args.push(output_str);

    // Executa o ffmpeg
    // Nota: Esta operação é bloqueante, mas será executada em uma thread
    // separada pelo Task::perform do Iced
    let result = Command::new("ffmpeg")
        .args(&args)
        .output();

    match result {
        Ok(output) => {
            if output.status.success() {
                ExtractionResult::success(input_path, output_path)
            } else {
                // Tenta extrair mensagem de erro do stderr
                let error_msg = String::from_utf8_lossy(&output.stderr);
                let short_error = error_msg
                    .lines()
                    .last()
                    .unwrap_or("Erro desconhecido do ffmpeg");
                
                ExtractionResult::failure(
                    input_path,
                    format!("ffmpeg falhou: {}", short_error),
                )
            }
        }
        Err(e) => {
            let error_msg = if e.kind() == std::io::ErrorKind::NotFound {
                "ffmpeg não encontrado. Verifique se está instalado e no PATH.".to_string()
            } else {
                format!("Erro ao executar ffmpeg: {}", e)
            };
            
            ExtractionResult::failure(input_path, error_msg)
        }
    }
}

/// Verifica se o ffmpeg está disponível no sistema
/// 
/// Útil para mostrar aviso ao usuário se a ferramenta não estiver instalada
pub fn is_ffmpeg_available() -> bool {
    Command::new("ffmpeg")
        .arg("-version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_output_format_extension() {
        assert_eq!(OutputFormat::Mp3.extension(), "mp3");
        assert_eq!(OutputFormat::Flac.extension(), "flac");
    }

    #[test]
    fn test_generate_output_path() {
        let input = PathBuf::from("/home/user/video.mkv");
        let output = generate_output_path(&input, OutputFormat::Mp3);
        
        assert!(output.is_some());
        let output = output.unwrap();
        assert_eq!(output.to_str().unwrap(), "/home/user/video.mp3");
    }

    #[test]
    fn test_generate_output_path_different_formats() {
        let input = PathBuf::from("/videos/movie.mkv");
        
        let mp3 = generate_output_path(&input, OutputFormat::Mp3).unwrap();
        assert!(mp3.to_str().unwrap().ends_with(".mp3"));
        
        let flac = generate_output_path(&input, OutputFormat::Flac).unwrap();
        assert!(flac.to_str().unwrap().ends_with(".flac"));
    }
}
