use crate::helpers::*;
use crate::ids::OMEN_OF_THE_SUN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Omen of the Sun: Flash
// When this enchantment enters, create two 1/1 white Human Soldier creature tokens and you gain 2 life.
// {2}{W}, Sacrifice this enchantment: Scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OMEN_OF_THE_SUN, "Omen of the Sun", "{2}{W}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::create_tokens(token("thb", token_ids::HUMAN_SOLDIER_1_1_WHITE), 2),
                Effect::gain_life(2),
            ]))
            .with_text("When this enchantment enters, create two 1/1 white Human Soldier creature tokens and you gain 2 life."),
        )
        .with_ability(omen_scry("{2}{W}"))
}
