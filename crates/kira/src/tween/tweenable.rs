use std::time::Duration;

use glam::{Quat, Vec3};

/// A trait for types that can be smoothly interpolated.
pub trait Tweenable: Copy {
	/// Returns an linearly interpolated value between `a` and `b`.
	///
	/// An amount of `0.0` should yield `a`, an amount of `1.0` should
	/// yield `b`, and an amount of `0.5` should yield a value halfway
	/// between `a` and `b`.
	#[must_use]
	fn interpolate(a: Self, b: Self, amount: f64) -> Self;
}

impl Tweenable for f32 {
	fn interpolate(a: Self, b: Self, amount: f64) -> Self {
		a + (b - a) * amount as f32
	}
}

impl Tweenable for f64 {
	fn interpolate(a: Self, b: Self, amount: f64) -> Self {
		a + (b - a) * amount
	}
}

impl Tweenable for Vec3 {
	fn interpolate(a: Self, b: Self, amount: f64) -> Self {
		a + (b - a) * amount as f32
	}
}

impl Tweenable for Quat {
	fn interpolate(a: Self, b: Self, amount: f64) -> Self {
		// glam propagates NaN components through slerp and turns a
		// zero quaternion into non-unit results, so fall back to the
		// finite operand (or identity) instead of poisoning gains.
		fn usable(q: Quat) -> bool {
			q.is_finite() && q.length_squared() > 0.0
		}
		match (usable(a), usable(b)) {
			(true, true) => a.slerp(b, amount as f32),
			(true, false) => a,
			(false, true) => b,
			(false, false) => Quat::IDENTITY,
		}
	}
}

impl Tweenable for Duration {
	fn interpolate(a: Self, b: Self, amount: f64) -> Self {
		let a_secs = a.as_secs_f64();
		let b_secs = b.as_secs_f64();
		Duration::from_secs_f64(a_secs + (b_secs - a_secs) * amount)
	}
}
