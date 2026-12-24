use crate::ids::RUST_MONSTER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Rust Monster: First strike
// Sacrifice an artifact: This creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUST_MONSTER, "Rust Monster", "{2}{R}", &["Beast"], 2, 1)
        .with_keywords(&[Keyword::FirstStrike])
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                )],
                vec![],
                Effect::pump_self(2, 0),
            )
            .with_text("Sacrifice an artifact: This creature gets +2/+0 until end of turn."),
        )
}
