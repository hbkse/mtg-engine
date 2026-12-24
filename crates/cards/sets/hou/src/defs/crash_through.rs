use crate::helpers::*;
use crate::ids::CRASH_THROUGH;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Crash Through: Creatures you control gain trample until end of turn. Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CRASH_THROUGH, "Crash Through", "{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Trample),
            Effect::draw(1),
        ]),
    )
}
