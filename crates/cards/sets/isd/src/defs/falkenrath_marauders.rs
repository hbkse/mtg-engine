use crate::helpers::*;
use crate::ids::FALKENRATH_MARAUDERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Falkenrath Marauders: Flying
// Haste (This creature can attack and {T} as soon as it comes under your control.)
// Whenever this creature deals combat damage to a player, put two +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FALKENRATH_MARAUDERS,
        "Falkenrath Marauders",
        "{3}{R}{R}",
        &["Vampire", "Warrior"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            plus_one(Objects::This, 2),
        )
        .with_text(
            "Whenever this creature deals combat damage to a player, put two +1/+1 counters on it.",
        ),
    )
}
