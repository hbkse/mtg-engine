use crate::helpers::*;
use crate::ids::MARCH_OF_THE_CANONIZED;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::mana::Color;

// March of the Canonized: When this enchantment enters, create X 1/1 white Vampire creature tokens with lifelink.
// At the beginning of your upkeep, if your devotion to white and black is seven or greater, create a 4/3 white and black Vampire Demon creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        MARCH_OF_THE_CANONIZED,
        "March of the Canonized",
        "{X}{W}{W}",
    )
    .with_ability(
        // Rule 107.3m: the X it was cast with.
        Ability::when_enters(Effect::create_tokens_for(
            PlayerRef::Controller,
            token("lcc", token_ids::VAMPIRE_1_1_WHITE),
            Amount::X,
        ))
        .with_text("When this enchantment enters, create X 1/1 white Vampire creature tokens with lifelink."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::AmountAtLeast {
                amount: Amount::Devotion(vec![Color::White, Color::Black]),
                n: 7,
            },
            vec![],
            Effect::create_tokens(token("lcc", token_ids::VAMPIRE_DEMON), 1),
        )
        .with_text("At the beginning of your upkeep, if your devotion to white and black is seven or greater, create a 4/3 white and black Vampire Demon creature token with flying."),
    )
}
