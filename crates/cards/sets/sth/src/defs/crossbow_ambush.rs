use crate::helpers::*;
use crate::ids::CROSSBOW_AMBUSH;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Crossbow Ambush: Creatures you control gain reach until end of turn. (They can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(CROSSBOW_AMBUSH, "Crossbow Ambush", "{G}").spell(
        vec![],
        Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Reach),
    )
}
