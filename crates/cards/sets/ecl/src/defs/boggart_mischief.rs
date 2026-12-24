use crate::helpers::*;
use crate::ids::BOGGART_MISCHIEF;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Boggart Mischief: When this enchantment enters, you may blight 1. If you do, create two 1/1 black and red Goblin creature tokens. (To blight 1, put a -1/-1 counter on a creature you control.)
// Whenever a Goblin creature you control dies, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BOGGART_MISCHIEF, "Boggart Mischief", "{2}{B}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Goblin"])
        .with_ability(
            Ability::when_enters(Effect::may_blight(
                1,
                Effect::create_tokens(token("ecl", token_ids::GOBLIN_1_1_BLACK_RED), 2),
            ))
            .with_text("When this enchantment enters, you may blight 1. If you do, create two 1/1 black and red Goblin creature tokens."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::dies(creatures_you_control().subtype("Goblin")),
                vec![],
                drain(1),
            )
            .with_text("Whenever a Goblin creature you control dies, each opponent loses 1 life and you gain 1 life."),
        )
}
