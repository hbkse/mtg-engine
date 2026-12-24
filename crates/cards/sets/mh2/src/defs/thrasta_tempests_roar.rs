use crate::helpers::*;
use crate::ids::THRASTA_TEMPESTS_ROAR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Thrasta, Tempest's Roar: This spell costs {3} less to cast for each other spell cast this turn.
// Trample, haste
// Trample over planeswalkers (This creature can deal excess combat damage to the controller of the planeswalker it's attacking.)
// Thrasta has hexproof as long as it entered this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRASTA_TEMPESTS_ROAR,
        "Thrasta, Tempest's Roar",
        "{10}{G}{G}",
        &["Dinosaur"],
        7,
        7,
    )
    .legendary()
    // Any player's spells; this one isn't cast yet as its cost is
    // determined (601.2f, 601.2i).
    .with_ability(Ability::CostsLessBy(Amount::Scaled(
        Box::new(Amount::count_this_turn(EventFilter::cast(
            Who::Any,
            ObjectFilter::spell(),
        ))),
        3,
    )))
    .with_keywords(&[
        Keyword::Trample,
        Keyword::Haste,
        Keyword::TrampleOverPlaneswalkers,
    ])
    .with_ability(self_static(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::permanent().entered_zone_this_turn(),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
        },
    ))
}
