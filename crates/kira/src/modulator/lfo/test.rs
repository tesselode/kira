use std::f64::consts::{FRAC_1_SQRT_2, TAU};

use approx::assert_relative_eq;
use atomic_arena::Arena;

use crate::info::MockInfoBuilder;
use crate::modulator::{
	Modulator, ModulatorBuilder, ModulatorId,
	lfo::{LfoBuilder, Waveform},
};

#[test]
fn sine() {
	test_waveform(
		Waveform::Sine,
		[
			0.0,
			FRAC_1_SQRT_2,
			1.0,
			FRAC_1_SQRT_2,
			0.0,
			-FRAC_1_SQRT_2,
			-1.0,
			-FRAC_1_SQRT_2,
		],
	);
}

#[test]
fn triangle() {
	test_waveform(
		Waveform::Triangle,
		[0.0, 0.5, 1.0, 0.5, 0.0, -0.5, -1.0, -0.5],
	);
}

#[test]
fn saw() {
	test_waveform(
		Waveform::Saw,
		[0.0, 0.25, 0.5, 0.75, -1.0, -0.75, -0.5, -0.25],
	);
}

#[test]
fn pulse() {
	test_waveform(
		Waveform::Pulse { width: 0.25 },
		[1.0, 1.0, -1.0, -1.0, -1.0, -1.0, -1.0, -1.0],
	);
	test_waveform(
		Waveform::Pulse { width: 0.75 },
		[1.0, 1.0, 1.0, 1.0, 1.0, 1.0, -1.0, -1.0],
	);
}

fn test_waveform(waveform: Waveform, values: [f64; 8]) {
	for (i, value) in values.iter().enumerate() {
		assert_relative_eq!(waveform.value(i as f64 / 8.0), *value);
	}
}

/// Tests that the value stays in the usual range if the phase
/// or the frequency is negative.
#[test]
fn negative_phase() {
	let info = MockInfoBuilder::new().build();
	for waveform in [
		Waveform::Sine,
		Waveform::Triangle,
		Waveform::Saw,
		Waveform::Pulse { width: 0.25 },
	] {
		for frequency in [1.0, -1.0] {
			let mut lfo = build_lfo(waveform, frequency, -0.3);
			let mut expected = build_lfo(waveform, frequency, 0.7);
			for _ in 0..16 {
				lfo.update(0.125, &info);
				expected.update(0.125, &info);
				assert_relative_eq!(lfo.value(), expected.value(), epsilon = 1e-9);
				assert!(lfo.value().abs() <= 1.0);
			}
		}
	}
}

/// `phase` is in turns, not in radians.
fn build_lfo(waveform: Waveform, frequency: f64, phase: f64) -> Box<dyn Modulator> {
	let (lfo, _) = LfoBuilder::new()
		.waveform(waveform)
		.frequency(frequency)
		.starting_phase(phase * TAU)
		.build(generate_fake_modulator_id());
	lfo
}

fn generate_fake_modulator_id() -> ModulatorId {
	let arena = Arena::<()>::new(1);
	ModulatorId(arena.controller().try_reserve().unwrap())
}
