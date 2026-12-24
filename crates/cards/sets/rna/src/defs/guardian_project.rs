use crate::helpers::*;
use crate::ids::GUARDIAN_PROJECT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Guardian Project: Whenever a nontoken creature you control enters, if it doesn't have the same name as another creature you control or a creature card in your graveyard, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GUARDIAN_PROJECT, "Guardian Project", "{3}{G}").with_ability(
        Ability::triggered_if(
            Trigger::enters(creatures_you_control().token(false)),
            // Rule 201.2c: a different name from every other creature you
            // control (not the entering one itself) and every creature card
            // in your graveyard.
            Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::in_zone(FilterZone::Any).different_name_from(
                    ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                        creatures_you_control().other_than(Objects::Triggering),
                        creature_card_in_your_graveyard(),
                    ]),
                ),
            },
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a nontoken creature you control enters, if it doesn't have the same name as another creature you control or a creature card in your graveyard, draw a card."),
    )
}
