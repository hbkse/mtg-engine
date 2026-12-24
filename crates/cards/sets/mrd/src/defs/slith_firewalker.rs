use crate::helpers::*;
use crate::ids::SLITH_FIREWALKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Slith Firewalker: Haste
// Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLITH_FIREWALKER,
        "Slith Firewalker",
        "{R}{R}",
        &["Slith"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Haste])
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
