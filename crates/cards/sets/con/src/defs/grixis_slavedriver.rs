use crate::helpers::*;
use crate::ids::GRIXIS_SLAVEDRIVER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Grixis Slavedriver: When this creature leaves the battlefield, create a 2/2 black Zombie creature token.
// Unearth {3}{B} ({3}{B}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRIXIS_SLAVEDRIVER,
        "Grixis Slavedriver",
        "{5}{B}",
        &["Zombie", "Giant"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::create_tokens(token("con", token_ids::ZOMBIE_2_2_BLACK), 1),
        )
        .with_text(
            "When this creature leaves the battlefield, create a 2/2 black Zombie creature token.",
        ),
    )
    .with_ability(Ability::unearth("{3}{B}"))
}
