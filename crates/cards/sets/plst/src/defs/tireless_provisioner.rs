use crate::helpers::*;
use crate::ids::TIRELESS_PROVISIONER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Tireless Provisioner: Landfall — Whenever a land you control enters, create a Food token or a Treasure token. (Food is an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life." Treasure is an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(TIRELESS_PROVISIONER, "Tireless Provisioner", "{2}{G}", &["Elf", "Scout"], 3, 2)
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![],
                Effect::ChoiceOf(vec![
                    Effect::create_tokens(token("mh2", token_ids::FOOD), 1),
                    Effect::create_tokens(token("mh2", token_ids::TREASURE), 1),
                ]),
            )
            .with_text("Landfall — Whenever a land you control enters, create a Food token or a Treasure token."),
        )
}
