use crate::helpers::*;
use crate::ids::TOPIARY_STOMPER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Topiary Stomper: Vigilance (Attacking doesn't cause this creature to tap.)
// When this creature enters, search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
// This creature can't attack or block unless you control seven or more lands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOPIARY_STOMPER,
        "Topiary Stomper",
        "{1}{G}{G}",
        &["Plant", "Dinosaur"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::when_enters(Effect::search_library(
            ObjectFilter::basic_land_card_in_library(),
            1,
            CardDestination::BattlefieldTapped,
        ))
        .with_text("When this creature enters, search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
    )
    .with_ability(self_static(
        Condition::Not(Box::new(control_at_least(
            ObjectFilter::permanent().with_type(CardType::Land),
            7,
        ))),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttackOrBlock,
        },
    ))
}
