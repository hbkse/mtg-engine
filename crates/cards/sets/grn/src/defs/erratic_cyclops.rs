use crate::helpers::*;
use crate::ids::ERRATIC_CYCLOPS;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};

// Erratic Cyclops: Trample
// Whenever you cast an instant or sorcery spell, this creature gets +X/+0 until end of turn, where X is that spell's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ERRATIC_CYCLOPS,
        "Erratic Cyclops",
        "{3}{R}",
        &["Cyclops", "Shaman"],
        0,
        8,
    )
    .with_keywords(&[Trample])
    .with_ability(
        // An X in its cost counts as chosen.
        Ability::triggered(
            you_cast_instant_or_sorcery(),
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::ManaValue,
                },
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("Whenever you cast an instant or sorcery spell, this creature gets +X/+0 until end of turn, where X is that spell's mana value."),
    )
}
