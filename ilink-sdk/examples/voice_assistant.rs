//! Voice Assistant Example
//!
//! This example demonstrates how to use the iLink SDK in a voice assistant context.
//! It shows basic commands that a voice assistant might execute.
//!
//! Run with: `cargo run --example voice_assistant --features btleplug`

use ilink_sdk::{IlinkLamp, IlinkResult};
use std::time::Duration;

#[tokio::main]
async fn main() -> IlinkResult<()> {
    println!("🎤 iLink Voice Assistant Demo");
    println!("==============================");

    // Create and connect to the lamp
    let mut lamp = IlinkLamp::new().await?;
    println!("🔍 Discovering iLink lamp...");
    lamp.discover_one().await?;
    println!("✅ Connected!");

    // Demo sequence
    demo_basic_commands(&mut lamp).await?;
    demo_color_commands(&mut lamp).await?;
    demo_effects(&mut lamp).await?;
    demo_state_query(&mut lamp).await?;

    // Clean up
    println!("\n👋 Turning off and disconnecting...");
    lamp.turn_off().await?;
    lamp.disconnect().await?;
    println!("✅ Done!");

    Ok(())
}

async fn demo_basic_commands(lamp: &mut IlinkLamp) -> IlinkResult<()> {
    println!("\n📋 Basic Commands Demo");
    println!("----------------------");

    println!("💡 Turning ON...");
    lamp.turn_on().await?;
    tokio::time::sleep(Duration::from_millis(500)).await;

    println!("💡 Turning OFF...");
    lamp.turn_off().await?;
    tokio::time::sleep(Duration::from_millis(500)).await;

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
        println!("🎨 Setting {} ({}, {}, {})...", name, r, g, b);
        lamp.set_rgb(r, g, b).await?;
        tokio::time::sleep(Duration::from_millis(800)).await;
    }

    println!("⚪ Setting White mode...");
    lamp.set_white().await?;
    tokio::time::sleep(Duration::from_millis(500)).await;

    Ok(())
}

async fn demo_effects(lamp: &mut IlinkLamp) -> IlinkResult<()> {
    println!("\n✨ Effects Demo");
    println!("---------------");

    use ilink_protocol::Effect;

    println!("🌈 Rainbow effect...");
    lamp.set_effect(Effect::Rainbow).await?;
    tokio::time::sleep(Duration::from_secs(3)).await;

    println!("🚨 Alarm effect...");
    lamp.set_effect(Effect::Alarm).await?;
    tokio::time::sleep(Duration::from_secs(3)).await;

    // Back to a solid color
    println!("🎨 Back to Blue...");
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
