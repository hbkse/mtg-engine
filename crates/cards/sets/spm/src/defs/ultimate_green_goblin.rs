use crate::helpers::*;
use crate::ids::ULTIMATE_GREEN_GOBLIN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ultimate Green Goblin: At the beginning of your upkeep, discard a card, then create a Treasure token.
// Mayhem {2}{B/R} (You may cast this card from your graveyard for {2}{B/R} if you discarded it this turn. Timing rules still apply.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ULTIMATE_GREEN_GOBLIN,
        "Ultimate Green Goblin",
        "{1}{B/R}{B/R}",
        &["Goblin", "Villain"],
        5,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                discard(1),
                Effect::create_tokens(token("spm", token_ids::TREASURE), 1),
            ]),
        )
        .with_text(
            "At the beginning of your upkeep, discard a card, then create a Treasure token.",
        ),
    )
    .with_ability(Ability::mayhem("{2}{B/R}"))
}
