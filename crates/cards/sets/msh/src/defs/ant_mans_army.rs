use crate::helpers::*;
use crate::ids::ANT_MANS_ARMY;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ant-Man's Army: When this creature enters, create a Food token or a Treasure token. (A Food token is an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life." A Treasure token is an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANT_MANS_ARMY, "Ant-Man's Army", "{2}{G}", &["Insect"], 3, 2)
        .with_ability(
            Ability::when_enters(Effect::ChoiceOf(vec![
                Effect::create_tokens(token("msh", token_ids::FOOD), 1),
                Effect::create_tokens(token("msh", token_ids::TREASURE), 1),
            ]))
            .with_text("When this creature enters, create a Food token or a Treasure token."),
        )
}
