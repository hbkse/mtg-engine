use crate::helpers::*;
use crate::ids::MITOTIC_SLIME;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mitotic Slime: When this creature dies, create two 2/2 green Ooze creature tokens. They have "When this token dies, create two 1/1 green Ooze creature tokens."
pub fn card() -> CardDefinition {
    CardDefinition::creature(MITOTIC_SLIME, "Mitotic Slime", "{4}{G}", &["Ooze"], 4, 4)
        .with_ability(
            Ability::when_dies(Effect::create_tokens(
                token("m11", token_ids::OOZE_2_2_GREEN_WHEN_THIS_CREATURE_DIES),
                2,
            ))
            .with_text("When this creature dies, create two 2/2 green Ooze creature tokens. They have \"When this token dies, create two 1/1 green Ooze creature tokens.\""),
        )
}
