use crate::helpers::*;
use crate::ids::HAVENGUL_VAMPIRE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Havengul Vampire: Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.
// Whenever another creature dies, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAVENGUL_VAMPIRE,
        "Havengul Vampire",
        "{3}{R}",
        &["Vampire"],
        2,
        2,
    )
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
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().other()),
            vec![],
            plus_one(Objects::This, 1),
        )
        .with_text("Whenever another creature dies, put a +1/+1 counter on this creature."),
    )
}
