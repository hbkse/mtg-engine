use crate::ids::SERRATED_BISKELION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Serrated Biskelion: {T}: Put a -1/-1 counter on this creature and a -1/-1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERRATED_BISKELION,
        "Serrated Biskelion",
        "{3}",
        &["Construct"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::MinusOneMinusOne,
                    count: Amount::Fixed(1),
                },
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::MinusOneMinusOne,
                    count: Amount::Fixed(1),
                },
            ]),
        )
        .with_text(
            "{T}: Put a -1/-1 counter on this creature and a -1/-1 counter on target creature.",
        ),
    )
}
