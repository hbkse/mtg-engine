use crate::helpers::creatures_you_control;
use crate::ids::HOMICIDE_INVESTIGATOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::EventFilter;

// Homicide Investigator: Whenever one or more nontoken creatures you control die, investigate. This ability triggers only once each turn. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(HOMICIDE_INVESTIGATOR, "Homicide Investigator", "{1}{B}", &["Human", "Detective"], 2, 2)
        .with_ability(
            Ability::triggered_once_per_turn(
                Trigger::OneOrMore(EventFilter::dies(creatures_you_control().token(false))),
                vec![],
                Effect::investigate(),
            )
            .with_text("Whenever one or more nontoken creatures you control die, investigate. This ability triggers only once each turn."),
        )
}
