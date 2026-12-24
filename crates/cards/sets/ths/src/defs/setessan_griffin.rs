use crate::helpers::*;
use crate::ids::SETESSAN_GRIFFIN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Setessan Griffin: Flying
// {2}{G}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SETESSAN_GRIFFIN, "Setessan Griffin", "{4}{W}", &["Griffin"], 3, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(vec![mana("{2}{G}{G}")], vec![], Effect::pump_self(2, 2))
                .activate_only_once_each_turn()
                .with_text("{2}{G}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn."),
        )
}
