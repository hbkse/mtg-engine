use crate::ids::HAND_OF_JUSTICE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hand of Justice: {T}, Tap three untapped white creatures you control: Destroy target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAND_OF_JUSTICE,
        "Hand of Justice",
        "{5}{W}",
        &["Avatar"],
        2,
        6,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::tap_matching(
                    ObjectFilter::creature().color(Color::White).you_control(),
                    3,
                ),
            ],
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{T}, Tap three untapped white creatures you control: Destroy target creature."),
    )
}
