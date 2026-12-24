use crate::helpers::*;
use crate::ids::OZAIS_CRUELTY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Ozai's Cruelty: Ozai's Cruelty deals 2 damage to target player. That player discards two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(OZAIS_CRUELTY, "Ozai's Cruelty", "{2}{B}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::damage(2, 0),
                discard_for(2, PlayerRef::Target(0)),
            ]),
        )
}
