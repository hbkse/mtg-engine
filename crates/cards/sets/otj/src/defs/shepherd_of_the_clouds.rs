use crate::helpers::*;
use crate::ids::SHEPHERD_OF_THE_CLOUDS;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Shepherd of the Clouds: Flying, vigilance
// When this creature enters, return target permanent card with mana value 3 or less from your graveyard to your hand. Return that card to the battlefield instead if you control a Mount.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHEPHERD_OF_THE_CLOUDS,
        "Shepherd of the Clouds",
        "{4}{W}",
        &["Pegasus"],
        4,
        3,
    )
    .with_keywords(&[Flying, Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                permanent_card(FilterZone::Graveyard)
                    .you_control()
                    .max_mana_value(3),
            )],
            Effect::if_else(
                you_control_one(ObjectFilter::permanent().subtype("Mount").you_control()),
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
                Effect::ReturnToHand(Objects::Target(0)),
            ),
        )
        .with_text("When this creature enters, return target permanent card with mana value 3 or less from your graveyard to your hand. Return that card to the battlefield instead if you control a Mount."),
    )
}
