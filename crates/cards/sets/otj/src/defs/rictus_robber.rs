use crate::helpers::*;
use crate::ids::RICTUS_ROBBER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Rictus Robber: When this creature enters, if a creature died this turn, create a 2/2 blue and black Zombie Rogue creature token.
// Plot {2}{B} (You may pay {2}{B} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RICTUS_ROBBER,
        "Rictus Robber",
        "{3}{B}",
        &["Zombie", "Rogue"],
        4,
        3,
    )
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::creature_died_this_turn(),
            vec![],
            Effect::create_tokens(token("otj", token_ids::ZOMBIE_ROGUE), 1),
        )
        .with_text("When this creature enters, if a creature died this turn, create a 2/2 blue and black Zombie Rogue creature token."),
    )
    .with_ability(Ability::plot("{2}{B}"))
}
