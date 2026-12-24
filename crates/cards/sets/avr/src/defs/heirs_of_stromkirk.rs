use crate::helpers::*;
use crate::ids::HEIRS_OF_STROMKIRK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Heirs of Stromkirk: Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that share a color with it.)
// Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEIRS_OF_STROMKIRK,
        "Heirs of Stromkirk",
        "{2}{R}{R}",
        &["Vampire"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Intimidate])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            plus_one(Objects::This, 1),
        )
        .with_text(
            "Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.",
        ),
    )
}
