use crate::helpers::*;
use crate::ids::SWARMING_GOBLINS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Swarming Goblins: When this creature enters, roll a d20.
// 1—9 | Create a 1/1 red Goblin creature token.
// 10—19 | Create two of those tokens.
// 20 | Create three of those tokens.
pub fn card() -> CardDefinition {
    let goblins = |n: u32| Effect::create_tokens(token("afr", token_ids::GOBLIN_1_1_RED), n);
    CardDefinition::creature(
        SWARMING_GOBLINS,
        "Swarming Goblins",
        "{4}{R}",
        &["Goblin"],
        4,
        3,
    )
    // Rules 706.1 / 706.3a.
    .with_ability(
        Ability::when_enters(Effect::roll_die(
            20,
            vec![
                (1, 9, goblins(1)),
                (10, 19, goblins(2)),
                (20, 20, goblins(3)),
            ],
        ))
        .with_text("When this creature enters, roll a d20."),
    )
}
