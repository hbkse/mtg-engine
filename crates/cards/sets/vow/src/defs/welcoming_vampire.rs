use crate::helpers::*;
use crate::ids::WELCOMING_VAMPIRE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::EventFilter;

// Welcoming Vampire: Flying
// Whenever one or more other creatures you control with power 2 or less enter, draw a card. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WELCOMING_VAMPIRE, "Welcoming Vampire", "{2}{W}", &["Vampire"], 2, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(EventFilter::enters(
                    creatures_you_control().other().max_power(2),
                )),
                vec![],
                Effect::draw(1),
            )
            .triggers_only_once_each_turn()
            .with_text("Whenever one or more other creatures you control with power 2 or less enter, draw a card. This ability triggers only once each turn."),
        )
}
