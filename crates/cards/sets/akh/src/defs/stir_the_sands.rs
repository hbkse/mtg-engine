use crate::helpers::*;
use crate::ids::STIR_THE_SANDS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Stir the Sands: Create three 2/2 black Zombie creature tokens.
// Cycling {3}{B} ({3}{B}, Discard this card: Draw a card.)
// When you cycle this card, create a 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STIR_THE_SANDS, "Stir the Sands", "{4}{B}{B}")
        .spell(
            vec![],
            Effect::create_tokens(token("akh", token_ids::ZOMBIE_2_2_BLACK), 3),
        )
        .with_ability(Ability::cycling("{3}{B}"))
        .with_ability(
            Ability::triggered(
                Trigger::CycleThis,
                vec![],
                Effect::create_tokens(token("akh", token_ids::ZOMBIE_2_2_BLACK), 1),
            )
            .with_text("When you cycle this card, create a 2/2 black Zombie creature token."),
        )
}
