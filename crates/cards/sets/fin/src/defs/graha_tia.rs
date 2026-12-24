use crate::helpers::*;
use crate::ids::GRAHA_TIA;
use mtg_engine_core::ability::{Ability, Keyword::Reach, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::EventFilter;

// G'raha Tia: Reach
// The Allagan Eye — Whenever one or more other creatures and/or artifacts you control die, draw a card. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRAHA_TIA, "G'raha Tia", "{4}{W}", &["Cat", "Archer"], 3, 5)
        .legendary()
        .with_keywords(&[Reach])
        .with_ability(
            Ability::triggered_once_per_turn(
                Trigger::OneOrMore(EventFilter::dies(
                    artifact_or_creature().you_control().other(),
                )),
                vec![],
                Effect::draw(1),
            )
            .with_text("The Allagan Eye — Whenever one or more other creatures and/or artifacts you control die, draw a card. This ability triggers only once each turn."),
        )
}
