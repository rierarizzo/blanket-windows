use super::{AudioData, AudioError, FrameSource};
use lewton::inside_ogg::OggStreamReader;
use std::io::Cursor;

/// Streaming, looping Vorbis decoder. It reopens the in-memory stream at EOF.
pub(crate) struct VorbisSource {
    data: AudioData,
    reader: Option<OggStreamReader<Cursor<AudioData>>>,
    packet: Vec<i16>,
    channels: usize,
    sample_rate: u32,
    frame_index: usize,
    packet_frames: usize,
}

impl VorbisSource {
    pub(crate) fn open(data: AudioData) -> Result<Self, AudioError> {
        let reader = open_reader(data.clone())?;
        let channels = usize::from(reader.ident_hdr.audio_channels);
        let sample_rate = reader.ident_hdr.audio_sample_rate;
        if !(1..=2).contains(&channels) {
            return Err(AudioError::Source(format!(
                "sound has {channels} channels; only mono and stereo are supported"
            )));
        }
        if sample_rate == 0 {
            return Err(AudioError::Source(
                "sound has an invalid sample rate".to_owned(),
            ));
        }
        Ok(Self {
            data,
            reader: Some(reader),
            packet: Vec::new(),
            channels,
            sample_rate,
            frame_index: 0,
            packet_frames: 0,
        })
    }

    fn read_packet(&mut self) -> Result<(), AudioError> {
        let mut reopened = false;
        loop {
            if self.reader.is_none() {
                if reopened {
                    return Err(AudioError::Source(
                        "the sound file contains no audio".to_owned(),
                    ));
                }
                reopened = true;
                self.reader = Some(open_reader(self.data.clone())?);
            }
            let reader = self.reader.as_mut().expect("reader was just opened");
            match reader.read_dec_packet_itl() {
                Ok(Some(samples)) if !samples.is_empty() => {
                    self.channels = usize::from(reader.ident_hdr.audio_channels);
                    self.sample_rate = reader.ident_hdr.audio_sample_rate;
                    self.packet_frames = samples.len() / self.channels.max(1);
                    self.packet = samples;
                    self.frame_index = 0;
                    return Ok(());
                }
                Ok(Some(_)) => {}
                Ok(None) => self.reader = None,
                Err(error) => {
                    return Err(AudioError::Source(format!(
                        "could not decode the sound: {error}"
                    )));
                }
            }
        }
    }
}

fn open_reader(data: AudioData) -> Result<OggStreamReader<Cursor<AudioData>>, AudioError> {
    OggStreamReader::new(Cursor::new(data))
        .map_err(|error| AudioError::Source(format!("could not open the sound: {error}")))
}

impl FrameSource for VorbisSource {
    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn next_frame(&mut self) -> Result<[f32; 2], AudioError> {
        if self.frame_index >= self.packet_frames {
            self.read_packet()?;
        }
        let index = self.frame_index;
        self.frame_index += 1;
        let scale = 1.0 / 32768.0;
        let frame = match self.channels {
            1 => {
                let sample = f32::from(self.packet[index]) * scale;
                [sample, sample]
            }
            _ => {
                let base = index * 2;
                [
                    f32::from(self.packet[base]) * scale,
                    f32::from(self.packet[base + 1]) * scale,
                ]
            }
        };
        Ok(frame)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decoding_a_sound_past_its_loop_boundary_succeeds() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../blanket-app/assets/sounds/storm.ogg");
        let data = AudioData::Shared(std::fs::read(path).unwrap().into());
        let mut source = VorbisSource::open(data).unwrap();
        // Storm is about 12.8 seconds long; decode 15 seconds to cross the rewind.
        let frames = source.sample_rate as usize * 15;
        for _ in 0..frames {
            source.next_frame().unwrap();
        }
    }
}
