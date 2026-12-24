use crate::helpers::*;
use crate::ids::NATURES_CLOAK;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;

// Nature's Cloak: Green creatures you control gain forestwalk until end of turn. (They can't be blocked as long as defending player controls a Forest.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NATURES_CLOAK, "Nature's Cloak", "{2}{G}").spell(
        vec![],
        Effect::gain_keyword(
            Objects::Matching(creatures_you_control().color(Color::Green)),
            Keyword::Forestwalk,
        ),
    )
}
