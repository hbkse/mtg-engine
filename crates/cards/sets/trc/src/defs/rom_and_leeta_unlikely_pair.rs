use crate::helpers::*;
use crate::ids::ROM_AND_LEETA_UNLIKELY_PAIR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Rom and Leeta, Unlikely Pair: Seek out — Whenever you draw your second card each turn, create two tapped Treasure tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROM_AND_LEETA_UNLIKELY_PAIR, "Rom and Leeta, Unlikely Pair", "{3}{R}", &["Ferengi", "Bajoran"], 4, 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::draws(Who::You, Some(2)),
                vec![],
                Effect::create_tokens(token("trc", token_ids::TREASURE), 2).tokens_tapped(),
            )
            .with_text("Seek out — Whenever you draw your second card each turn, create two tapped Treasure tokens."),
        )
}
