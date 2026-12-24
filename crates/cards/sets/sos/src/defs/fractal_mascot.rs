use crate::ids::FRACTAL_MASCOT;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Fractal Mascot: Trample
// When this creature enters, tap target creature an opponent controls. Put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(FRACTAL_MASCOT, "Fractal Mascot", "{4}{G}{U}", &["Fractal", "Elk"], 6, 6)
        .with_keywords(&[Trample])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().opponent_controls()],
                Effect::seq(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::PutCounters {
                        on: Objects::Target(0),
                        counter: CounterKind::Named("stun".to_string()),
                        count: Amount::Fixed(1),
                    },
                ]),
            )
            .with_text("When this creature enters, tap target creature an opponent controls. Put a stun counter on it."),
        )
}
