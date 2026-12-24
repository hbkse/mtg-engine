use crate::helpers::*;
use crate::ids::SLITH_ASCENDANT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Slith Ascendant: Flying
// Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLITH_ASCENDANT,
        "Slith Ascendant",
        "{1}{W}{W}",
        &["Slith"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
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
