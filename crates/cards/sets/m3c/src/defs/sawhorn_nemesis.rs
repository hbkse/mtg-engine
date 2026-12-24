use crate::ids::SAWHORN_NEMESIS;
use mtg_engine_core::ability::{
    Ability, EnterChoiceKind, Instead, ProposedEvent, StaticAbility, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Sawhorn Nemesis: As this creature enters, choose a player.
// If a source would deal damage to the chosen player or a permanent they control, it deals double that damage instead.
pub fn card() -> CardDefinition {
    // Rule 614.1a. The chosen player is you or your opponent.
    let doubles = |chosen: PlayerRef, who: Who| {
        Ability::as_long_as(
            Condition::SamePlayer(PlayerRef::ChosenPlayer, chosen),
            StaticAbility::Replace {
                event: ProposedEvent::damage_dealt(
                    ObjectFilter::in_zone(FilterZone::Any),
                    Some(ObjectFilter::permanent().controlled_by(ControllerFilter::ChosenPlayer)),
                    Some(who),
                ),
                instead: Instead::Double,
            },
        )
    };
    CardDefinition::creature(
        SAWHORN_NEMESIS,
        "Sawhorn Nemesis",
        "{3}{R}",
        &["Dinosaur"],
        2,
        4,
    )
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Player))
    .with_ability(doubles(PlayerRef::Controller, Who::You))
    .with_ability(doubles(PlayerRef::EachOpponent, Who::Opponent))
}
