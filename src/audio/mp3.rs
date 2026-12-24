//! Gemeinsamer MP3-Import vor dem Start des Audiothreads.
use std::io::Cursor;
use symphonia::core::{
    audio::SampleBuffer, codecs::DecoderOptions, errors::Error, formats::FormatOptions,
    io::MediaSourceStream, meta::MetadataOptions, probe::Hint,
};

pub(super) fn decode(
    bytes: impl AsRef<[u8]> + Send + Sync + 'static,
) -> Result<(Vec<[i16; 2]>, f64), Error> {
    let stream = MediaSourceStream::new(Box::new(Cursor::new(bytes)), Default::default());
    let mut hint = Hint::new();
    hint.with_extension("mp3");
    let mut file = symphonia::default::get_probe()
        .format(
            &hint,
            stream,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )?
        .format;
    let track = file
        .default_track()
        .ok_or(Error::Unsupported("MP3 ohne Tonspur"))?;
    let mut decoder =
        symphonia::default::get_codecs().make(&track.codec_params, &DecoderOptions::default())?;
    let mut audio = Vec::new();
    let mut rate = 0.;

    loop {
        let packet = match file.next_packet() {
            Ok(packet) => packet,
            Err(Error::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(e) => return Err(e),
        };
        let decoded = decoder.decode(&packet)?;
        let spec = *decoded.spec();
        if !(1..=2).contains(&spec.channels.count()) {
            return Err(Error::Unsupported("Mono oder Stereo erwartet"));
        }
        rate = spec.rate as f64;
        let mut pcm = SampleBuffer::<i16>::new(decoded.capacity() as u64, spec);
        pcm.copy_interleaved_ref(decoded);
        for f in pcm.samples().chunks_exact(spec.channels.count()) {
            audio.push([f[0], f[f.len() - 1]]);
        }
    }
    if rate == 0. || audio.is_empty() {
        return Err(Error::DecodeError("MP3 ohne Samples"));
    }
    Ok((audio, rate))
}
