//! Authored scheduling tests, not evidence of original-game movement fidelity.
use std::time::Duration;

use sm64_sim::clock::{FrameClock, MAX_FRAME_DELTA};
use sm64_sim::input::{ControllerInput, TickInput};
use sm64_sim::{Error, MarioState, Runner, TickModel};

struct Toy;
impl TickModel for Toy {
    fn tick(&mut self, state: &mut MarioState, input: TickInput, _: u64) -> Result<(), Error> {
        state.position[0] += f32::from(input.raw.stick_y);
        Ok(())
    }
}

#[test]
fn rendering_rates_produce_identical_tick_input_results() {
    for fps in [20u64, 30, 60, 120, 144, 240] {
        let mut clock = FrameClock::default();
        let mut runner = Runner::new(MarioState::default(), Toy).unwrap();
        let mut previous_ns = 0;
        for frame in 1..=fps * 10 {
            // Partition exactly ten seconds, including fractional frame lengths.
            let now_ns = frame * 1_000_000_000 / fps;
            let plan = clock.advance(Duration::from_nanos(now_ns - previous_ns));
            previous_ns = now_ns;
            assert!((0.0..1.0).contains(&plan.alpha));
            assert_eq!(plan.dropped_time, Duration::ZERO);
            for _ in 0..plan.steps {
                let stick_y = if runner.tick() < 150 { 1 } else { -1 };
                runner
                    .step(ControllerInput {
                        stick_y,
                        ..Default::default()
                    })
                    .unwrap();
            }
        }
        assert_eq!(runner.tick(), 300, "render FPS {fps}");
        assert_eq!(runner.state().position[0], 0.0, "render FPS {fps}");
        assert_eq!(clock.advance(Duration::ZERO).alpha, 0.0);
    }
}

#[test]
fn irregular_frames_preserve_time_and_fraction() {
    let mut clock = FrameClock::default();
    let mut ticks = 0;
    for millis in [7, 13, 80, 2, 198, 200, 250, 250] {
        ticks += clock.advance(Duration::from_millis(millis)).steps;
    }
    assert_eq!(ticks, 30);
    let half = clock.advance(Duration::from_millis(50));
    assert_eq!(half.steps, 1);
    assert_eq!(half.alpha, 0.5);
}

#[test]
fn stalls_are_bounded_reported_and_do_not_create_future_backlog() {
    let mut clock = FrameClock::default();
    clock.advance(Duration::from_millis(30));
    let plan = clock.advance(Duration::MAX);
    assert_eq!(plan.steps, 8);
    assert_eq!(plan.alpha, 0.4);
    assert_eq!(plan.dropped_time, Duration::MAX - MAX_FRAME_DELTA);
    assert_eq!(clock.advance(Duration::ZERO).steps, 0);
    clock.reset();
    let plan = clock.advance(Duration::ZERO);
    assert_eq!(plan.steps, 0);
    assert_eq!(plan.alpha, 0.0);
}

#[test]
fn flat_walk_states_match_explicit_replay_at_every_tick() {
    use sm64_sim::movement::{FlatWalk, Scenario};

    let scenario: Scenario = serde_json::from_str(include_str!(
        "../../../docs/examples/authored-movement.json"
    ))
    .unwrap();
    let expected = scenario.run().unwrap();
    for fps in [20u64, 30, 60, 144, 240] {
        let mut runner = Runner::with_snapshot(
            scenario.initial_state,
            scenario.start_tick,
            scenario.previous_input,
            FlatWalk::new(scenario.lane).unwrap(),
        )
        .unwrap();
        let mut clock = FrameClock::default();
        let mut consumed = 0;
        let mut previous_ns = 0;
        for frame in 1..=fps * 2 {
            let now_ns = frame * 1_000_000_000 / fps;
            let plan = clock.advance(Duration::from_nanos(now_ns - previous_ns));
            previous_ns = now_ns;
            for _ in 0..plan.steps {
                let Some(expected) = expected.frames.get(consumed) else {
                    break;
                };
                assert_eq!(runner.tick(), expected.tick);
                runner.step(expected.input).unwrap();
                assert_eq!(
                    runner.state(),
                    &expected.state,
                    "FPS {fps}, tick {consumed}"
                );
                consumed += 1;
            }
        }
        assert_eq!(consumed, expected.frames.len());
        assert!(runner.into_model().complete());
    }
}
