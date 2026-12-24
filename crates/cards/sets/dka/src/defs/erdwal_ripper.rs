use crate::ids::ERDWAL_RIPPER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Erdwal Ripper: Haste
// Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ERDWAL_RIPPER,
        "Erdwal Ripper",
        "{1}{R}{R}",
        &["Vampire"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text(
            "Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.",
        ),
    )
}
