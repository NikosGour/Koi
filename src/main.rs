use std::arch::x86_64::_mm256_i32gather_epi64;
use rodio::microphone::MicrophoneBuilder;
use rodio::{Player, Source};
use std::error::Error;
use std::thread;
use std::time::Duration;
use rodio::source::SineWave;

fn main() -> Result<(), Box<dyn Error>> {
    // let host = rodio::cpal::default_host();
    // println!("[INFO] Input");
    // if let Ok(devices) = host.input_devices() {
    //     for device in devices {
    //         dbg!(device);
    //     }
    // }
    //
    // println!("[INFO] Output");
    // if let Ok(devices) = host.output_devices() {
    //     for device in devices {
    //         dbg!(device);
    //     }
    // }

    let mic = MicrophoneBuilder::new()
        .default_device()
        .unwrap()
        .default_config()
        .unwrap()
        .open_stream()
        .unwrap();


    let speakers = rodio::DeviceSinkBuilder::from_default_device()
        .unwrap()
        .open_stream()
        .unwrap();
    // rodio::play(&speakers.mixer(), samples)?;
    let player = Player::connect_new(speakers.mixer());



    let samples = mic.take_duration(Duration::from_secs(30));
    thread::sleep(Duration::from_secs(1));
    // let samples = SineWave::new(440.0).take_duration(Duration::from_secs_f32(5_f32)).amplify(0.20);
    player.append(samples);
    player.play();

    // thread::sleep(Duration::from_secs(5));
    player.sleep_until_end();
    Ok(())
}
