use crate::helpers::*;
use crate::ids::VIAL_SMASHER_THE_FIERCE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Vial Smasher the Fierce: Whenever you cast your first spell each turn, choose an opponent at random. Vial Smasher deals damage equal to that spell's mana value to that player or a planeswalker that player controls.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIAL_SMASHER_THE_FIERCE,
        "Vial Smasher the Fierce",
        "{1}{B}{R}",
        &["Goblin", "Berserker"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Partner])
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 1),
            vec![],
            // The one opponent is the one chosen at random (102.2). Ruling: you
            // choose between them and their planeswalkers as it resolves.
            Effect::DealDamageToPlayerOrPlaneswalker {
                from: Objects::This,
                player: PlayerRef::EachOpponent,
                amount: that_spells_mana_value(),
            },
        )
        .with_text(
            "Whenever you cast your first spell each turn, choose an opponent at random. Vial Smasher deals damage equal to that spell's mana value to that player or a planeswalker that player controls.",
        ),
    )
}
