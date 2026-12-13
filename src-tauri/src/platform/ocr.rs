//! OCR do próprio Windows (`Windows.Media.Ocr`, WinRT). Usa os idiomas
//! instalados no perfil do usuário; nada de modelo embutido (ADR 0016).

use std::io;

use windows::{
    Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap},
    Media::Ocr::OcrEngine,
    Storage::Streams::DataWriter,
};

use super::Frame;

fn err(e: windows::core::Error) -> io::Error {
    io::Error::other(e.message())
}

/// Texto reconhecido, uma linha por linha detectada. Bloqueante: chamar fora
/// da thread principal.
pub fn recognize(frame: &Frame) -> io::Result<String> {
    let engine = OcrEngine::TryCreateFromUserProfileLanguages().map_err(|_| {
        io::Error::other("nenhum idioma com OCR instalado no Windows (Configurações → Idioma)")
    })?;
    let max = OcrEngine::MaxImageDimension().map_err(err)?;
    let image = upscale_small(frame, max);
    if image.width > max || image.height > max {
        return Err(io::Error::other(format!(
            "área grande demais para o OCR do Windows (máximo {max} px por lado)"
        )));
    }
    // O WinRT quer BGRA; o frame é RGBA.
    let mut bgra = image.rgba.clone();
    for px in bgra.as_chunks_mut::<4>().0 {
        px.swap(0, 2);
    }
    let writer = DataWriter::new().map_err(err)?;
    writer.WriteBytes(&bgra).map_err(err)?;
    let buffer = writer.DetachBuffer().map_err(err)?;
    let bitmap = SoftwareBitmap::CreateCopyFromBuffer(
        &buffer,
        BitmapPixelFormat::Bgra8,
        image.width as i32,
        image.height as i32,
    )
    .map_err(err)?;
    let result = engine
        .RecognizeAsync(&bitmap)
        .map_err(err)?
        .join()
        .map_err(err)?;
    let mut lines = Vec::new();
    for line in result.Lines().map_err(err)? {
        lines.push(line.Text().map_err(err)?.to_string_lossy());
    }
    Ok(lines.join("\n"))
}

/// Texto de interface costuma ter ~12 px de altura: o OCR acerta bem mais
/// com 2× (vizinho mais próximo, sem interpolar).
fn upscale_small(frame: &Frame, max: u32) -> std::borrow::Cow<'_, Frame> {
    let (w, h) = (frame.width, frame.height);
    if w * 2 > max || h * 2 > max || h >= 400 {
        return std::borrow::Cow::Borrowed(frame);
    }
    let mut rgba = Vec::with_capacity(frame.rgba.len() * 4);
    for y in 0..h as usize * 2 {
        let row = &frame.rgba[(y / 2) * w as usize * 4..][..w as usize * 4];
        for px in row.as_chunks::<4>().0 {
            rgba.extend_from_slice(px);
            rgba.extend_from_slice(px);
        }
    }
    std::borrow::Cow::Owned(Frame {
        width: w * 2,
        height: h * 2,
        rgba,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fonte 5×7 só com as letras do teste.
    fn glyph(c: char) -> [u8; 7] {
        match c {
            'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
            'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
            'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
            'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
            'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
            'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
            _ => [0; 7],
        }
    }

    /// Texto preto em fundo branco, cada pixel da fonte vira `scale`×`scale`.
    fn render(text: &str, scale: u32) -> Frame {
        let pad = 4 * scale;
        let width = pad * 2 + text.len() as u32 * 6 * scale;
        let height = pad * 2 + 7 * scale;
        let mut rgba = vec![255u8; (width * height * 4) as usize];
        for (i, c) in text.chars().enumerate() {
            for (row, bits) in glyph(c).iter().enumerate() {
                for col in 0..5u32 {
                    if bits & (0x10 >> col) == 0 {
                        continue;
                    }
                    for dy in 0..scale {
                        for dx in 0..scale {
                            let x = pad + (i as u32 * 6 + col) * scale + dx;
                            let y = pad + row as u32 * scale + dy;
                            let at = ((y * width + x) * 4) as usize;
                            rgba[at..at + 3].fill(0);
                        }
                    }
                }
            }
        }
        Frame {
            width,
            height,
            rgba,
        }
    }

    #[test]
    fn recognizes_rendered_text() {
        match recognize(&render("OCS TEXTO", 6)) {
            // Fonte pixelada: aceita ruído de pontuação ("OC.S").
            Ok(text) => assert!(
                text.starts_with("OC") && text.ends_with("TEXTO"),
                "lido: {text:?}"
            ),
            // Máquina sem idioma com OCR: não dá para testar aqui.
            Err(e) if e.to_string().contains("idioma") => eprintln!("pulado: {e}"),
            Err(e) => panic!("{e}"),
        }
    }

    #[test]
    fn upscales_only_small_images() {
        let small = render("O", 2);
        let up = upscale_small(&small, 2600);
        assert_eq!((up.width, up.height), (small.width * 2, small.height * 2));
        let big = Frame {
            width: 2000,
            height: 500,
            rgba: vec![0; 2000 * 500 * 4],
        };
        assert_eq!(upscale_small(&big, 2600).width, 2000);
    }
}
