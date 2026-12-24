use crate::helpers::{creatures_you_control, mana};
use crate::ids::AGENCY_CORONER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Agency Coroner: {2}{B}, Sacrifice another creature: Draw a card. If the sacrificed creature was suspected, draw two cards instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AGENCY_CORONER, "Agency Coroner", "{4}{B}", &["Ogre", "Cleric"], 3, 6)
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}{B}"),
                    Cost::SacrificeMatching(creatures_you_control().other()),
                ],
                vec![],
                // Rule 608.2h: whether it was suspected as it last existed.
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::PaidForCost,
                        filter: ObjectFilter::in_zone(FilterZone::Any).suspected(true),
                    },
                    Effect::draw(2),
                    Effect::draw(1),
                ),
            )
            .with_text("{2}{B}, Sacrifice another creature: Draw a card. If the sacrificed creature was suspected, draw two cards instead."),
        )
}
