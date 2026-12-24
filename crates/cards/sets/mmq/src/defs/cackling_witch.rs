use crate::helpers::*;
use crate::ids::CACKLING_WITCH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Cackling Witch: {X}{B}, {T}, Discard a card: Target creature gets +X/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CACKLING_WITCH,
        "Cackling Witch",
        "{1}{B}",
        &["Human", "Spellshaper"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{X}{B}"), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::X,
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("{X}{B}, {T}, Discard a card: Target creature gets +X/+0 until end of turn."),
    )
}
