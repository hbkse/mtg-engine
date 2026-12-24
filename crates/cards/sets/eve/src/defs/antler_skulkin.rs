use crate::helpers::*;
use crate::ids::ANTLER_SKULKIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Antler Skulkin: {2}: Target white creature gains persist until end of turn. (When it dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANTLER_SKULKIN,
        "Antler Skulkin",
        "{5}",
        &["Scarecrow"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().color(Color::White),
            )],
            Effect::gain_ability(Objects::Target(0), Ability::persist()),
        )
        .with_text("{2}: Target white creature gains persist until end of turn."),
    )
}
