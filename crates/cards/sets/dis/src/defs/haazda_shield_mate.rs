use crate::helpers::*;
use crate::ids::HAAZDA_SHIELD_MATE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Haazda Shield Mate: At the beginning of your upkeep, sacrifice this creature unless you pay {W}{W}.
// {W}: The next time a source of your choice would deal damage to you this turn, prevent that damage.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAAZDA_SHIELD_MATE,
        "Haazda Shield Mate",
        "{2}{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::You),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{W}{W}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::Matching(
                    ObjectFilter::attached_self(),
                )))),
            },
        )
        .with_text("At the beginning of your upkeep, sacrifice this creature unless you pay {W}{W}."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}")],
            vec![],
            Effect::prevent_next_from_chosen_source(ObjectFilter::in_zone(FilterZone::Any), None),
        )
        .with_text("{W}: The next time a source of your choice would deal damage to you this turn, prevent that damage."),
    )
}
