//! Voice Assistant Example
//!
//! This example demonstrates how to use the iLink SDK in a voice assistant context.
//! It shows basic commands that a voice assistant might execute.
//!
//! Run with: `cargo run --example voice_assistant --features btleplug`

use ilink_sdk::{IlinkError, IlinkLamp, IlinkResult};
use std::io::{self, Write};

#[tokio::main]
async fn main() -> IlinkResult<()> {
    println!("🎤 iLink Voice Assistant Demo");
    println!("==============================");
    println!("This example will guide you through controlling an iLink lamp interactively.");
    println!("Press Enter to continue after each step, or 'q' + Enter to quit.\n");

    // Create and connect to the lamp
    println!("🔧 Initializing Bluetooth...");
    let mut lamp = IlinkLamp::new().await?;
    println!("✅ Bluetooth initialized");

    println!("\n🔍 Discovering iLink lamp (Service UUID: 0000a032-0000-1000-8000-00805f9b34fb)...");
    println!("   Make sure your lamp is in pairing mode (usually: power on/off quickly 3-5 times)");

    match lamp.discover_one().await {
        Ok(_) => println!("✅ Connected to lamp!"),
        Err(e) => {
            eprintln!("❌ Failed to discover lamp: {}", e);
            eprintln!("   Troubleshooting:");
            eprintln!("   1. Make sure lamp is powered on and in pairing mode");
            eprintln!("   2. Ensure no other device is connected to the lamp");
            eprintln!("   3. Try running with: sudo (for Bluetooth permissions)");
            eprintln!("   4. Check: bluetoothctl -> scan on -> devices");
            return Err(e);
        }
    }

    wait_for_enter("Press Enter to start basic commands demo...").await?;

    // Demo sequence with user prompts
    demo_basic_commands(&mut lamp).await?;
    wait_for_enter("Press Enter for color commands demo...").await?;

    demo_color_commands(&mut lamp).await?;
    wait_for_enter("Press Enter for effects demo...").await?;

    demo_effects(&mut lamp).await?;
    wait_for_enter("Press Enter for state query demo...").await?;

    demo_state_query(&mut lamp).await?;

    // Interactive mode
    println!("\n🎮 Interactive Mode - Type commands to control the lamp");
    println!("Commands: on, off, rgb R G B, white, rainbow, alarm, state, quit");
    interactive_mode(&mut lamp).await?;

    // Clean up
    println!("\n👋 Turning off and disconnecting...");
    lamp.turn_off().await?;
    lamp.disconnect().await?;
    println!("✅ Done!");

    Ok(())
}

async fn wait_for_enter(prompt: &str) -> IlinkResult<()> {
    print!("{}", prompt);
    io::stdout()
        .flush()
        .map_err(|e| IlinkError::InvalidParameter(e.to_string()))?;
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .map_err(|e| IlinkError::InvalidParameter(e.to_string()))?;
    if input.trim().eq_ignore_ascii_case("q") {
        std::process::exit(0);
    }
    Ok(())
}

async fn demo_basic_commands(lamp: &mut IlinkLamp) -> IlinkResult<()> {
    println!("\n📋 Basic Commands Demo");
    println!("----------------------");

    println!("💡 Turning ON...");
    lamp.turn_on().await?;
    wait_for_enter("Press Enter to turn OFF...").await?;

    println!("💡 Turning OFF...");
    lamp.turn_off().await?;
    wait_for_enter("Press Enter to turn ON again...").await?;

    println!("💡 Turning ON again...");
    lamp.turn_on().await?;

    Ok(())
}

async fn demo_color_commands(lamp: &mut IlinkLamp) -> IlinkResult<()> {
    println!("\n🎨 Color Commands Demo");
    println!("----------------------");

    let colors = [
        ("Red", (255, 0, 0)),
        ("Green", (0, 255, 0)),
        ("Blue", (0, 0, 255)),
        ("Yellow", (255, 255, 0)),
        ("Cyan", (0, 255, 255)),
        ("Magenta", (255, 0, 255)),
        ("Warm White", (255, 200, 150)),
    ];

    for (name, (r, g, b)) in colors {
        println!("\n🎨 Setting {} ({}, {}, {})...", name, r, g, b);
        lamp.set_rgb(r, g, b).await?;
        wait_for_enter("Press Enter for next color...").await?;
    }

    println!("\n⚪ Setting White mode...");
    lamp.set_white().await?;
    wait_for_enter("Press Enter for effects demo...").await?;

    Ok(())
}

async fn demo_effects(lamp: &mut IlinkLamp) -> IlinkResult<()> {
    println!("\n✨ Effects Demo");
    println!("---------------");

    use ilink_protocol::Effect;

    println!("\n🌈 Rainbow effect (will run for 5 seconds)...");
    lamp.set_effect(Effect::Rainbow).await?;
    wait_for_enter("Press Enter to stop rainbow and try alarm...").await?;

    println!("\n🚨 Alarm effect (will run for 5 seconds)...");
    lamp.set_effect(Effect::Alarm).await?;
    wait_for_enter("Press Enter to stop alarm and return to blue...").await?;

    // Back to a solid color
    println!("\n🎨 Back to Blue...");
    lamp.set_rgb(0, 0, 255).await?;

    Ok(())
}

async fn demo_state_query(lamp: &mut IlinkLamp) -> IlinkResult<()> {
    println!("\n📊 State Query Demo");
    println!("-------------------");

    let state = lamp.state().await;
    println!("Current state: {}", state);
    println!("  Power: {}", if state.power { "ON" } else { "OFF" });
    println!("  RGB: ({}, {}, {})", state.rgb.r, state.rgb.g, state.rgb.b);
    println!("  White mode: {}", state.white_mode);
    println!("  Effect: {:?}", state.effect);

    // Simulate voice command: "What color is the lamp?"
    let color_desc = match state.current_rgb() {
        Some(rgb) => format!("RGB({}, {}, {})", rgb.r, rgb.g, rgb.b),
        None => "Effect mode (no solid color)".to_string(),
    };
    println!(
        "\n🤖 Voice assistant would say: \"The lamp is currently {}.\"",
        color_desc
    );

    Ok(())
}

async fn interactive_mode(lamp: &mut IlinkLamp) -> IlinkResult<()> {
    use ilink_protocol::Effect;
    use std::io::{self, Write};

    loop {
        print!("\n💡 Enter command (on/off/rgb R G B/white/rainbow/alarm/state/quit): ");
        io::stdout()
            .flush()
            .map_err(|e| IlinkError::InvalidParameter(e.to_string()))?;

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .map_err(|e| IlinkError::InvalidParameter(e.to_string()))?;
        let input = input.trim();

        if input.is_empty() {
            continue;
        }

        let parts: Vec<&str> = input.split_whitespace().collect();
        let cmd = parts[0].to_lowercase();

        match cmd.as_str() {
            "on" => {
                println!("💡 Turning ON...");
                lamp.turn_on().await?;
            }
            "off" => {
                println!("💡 Turning OFF...");
                lamp.turn_off().await?;
            }
            "rgb" => {
                if parts.len() != 4 {
                    println!("Usage: rgb R G B (values 0-255)");
                    continue;
                }
                let r = parts[1].parse::<u8>().unwrap_or(0);
                let g = parts[2].parse::<u8>().unwrap_or(0);
                let b = parts[3].parse::<u8>().unwrap_or(0);
                println!("🎨 Setting RGB({}, {}, {})...", r, g, b);
                lamp.set_rgb(r, g, b).await?;
            }
            "white" => {
                println!("⚪ Setting White mode...");
                lamp.set_white().await?;
            }
            "rainbow" => {
                println!("🌈 Rainbow effect...");
                lamp.set_effect(Effect::Rainbow).await?;
            }
            "alarm" => {
                println!("🚨 Alarm effect...");
                lamp.set_effect(Effect::Alarm).await?;
            }
            "state" => {
                let state = lamp.state().await;
                println!("Current state: {}", state);
                println!("  Power: {}", if state.power { "ON" } else { "OFF" });
                println!("  RGB: ({}, {}, {})", state.rgb.r, state.rgb.g, state.rgb.b);
                println!("  White mode: {}", state.white_mode);
                println!("  Effect: {:?}", state.effect);
            }
            "quit" | "exit" | "q" => {
                println!("👋 Exiting interactive mode...");
                break;
            }
            _ => {
                println!("Unknown command: {}. Available: on, off, rgb R G B, white, rainbow, alarm, state, quit", cmd);
            }
        }
    }

    Ok(())
}
