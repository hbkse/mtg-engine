use crate::helpers::*;
use crate::ids::TROSTANI_SELESNYAS_VOICE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Trostani, Selesnya's Voice: Whenever another creature you control enters, you gain life equal to that creature's toughness.
// {1}{G}{W}, {T}: Populate. (Create a token that's a copy of a creature token you control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TROSTANI_SELESNYAS_VOICE,
        "Trostani, Selesnya's Voice",
        "{G}{G}{W}{W}",
        &["Dryad"],
        2,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            another_creature_enters(),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Toughness,
                },
            },
        )
        .with_text("Whenever another creature you control enters, you gain life equal to that creature's toughness."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}{W}"), Cost::Tap],
            vec![],
            Effect::populate(),
        )
        .with_text("{1}{G}{W}, {T}: Populate. (Create a token that's a copy of a creature token you control.)"),
    )
}
