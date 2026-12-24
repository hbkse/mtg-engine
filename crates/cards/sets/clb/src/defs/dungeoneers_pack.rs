use crate::helpers::*;
use crate::ids::DUNGEONEERS_PACK;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Dungeoneer's Pack: This artifact enters tapped.
// {2}, {T}, Sacrifice this artifact: You take the initiative, gain 3 life, draw a card, and create a Treasure token. Activate only as a sorcery. (A Treasure token is an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DUNGEONEERS_PACK, "Dungeoneer's Pack", "{3}")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![
                    Effect::take_the_initiative(),
                    Effect::gain_life(3),
                    Effect::draw(1),
                    Effect::create_tokens(token("clb", token_ids::TREASURE), 1),
                ]),
            )
            .with_text("{2}, {T}, Sacrifice this artifact: You take the initiative, gain 3 life, draw a card, and create a Treasure token. Activate only as a sorcery."),
        )
}
