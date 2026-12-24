use crate::helpers::*;
use crate::ids::WEIRDING_SHAMAN;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Weirding Shaman: {3}{B}, Sacrifice a Goblin: Create two 1/1 black Goblin Rogue creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WEIRDING_SHAMAN,
        "Weirding Shaman",
        "{1}{B}",
        &["Goblin", "Shaman"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{3}{B}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Goblin").you_control()),
            ],
            vec![],
            Effect::create_tokens(token("mor", token_ids::GOBLIN_ROGUE), 2),
        )
        .with_text(
            "{3}{B}, Sacrifice a Goblin: Create two 1/1 black Goblin Rogue creature tokens.",
        ),
    )
}
