use crate::helpers::*;
use crate::ids::DATA_PROFESSOR_OF_HUMANITIES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Data, Professor of Humanities: Seek out — Whenever you draw your second card each turn, create two 1/1 blue Faerie creature tokens with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DATA_PROFESSOR_OF_HUMANITIES,
        "Data, Professor of Humanities",
        "{3}{U}",
        &["Android", "Scientist"],
        3,
        4,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![],
            Effect::create_tokens(token("trc", token_ids::FAERIE_1_1_BLUE_FLYING), 2),
        )
        .with_text("Seek out — Whenever you draw your second card each turn, create two 1/1 blue Faerie creature tokens with flying."),
    )
}
