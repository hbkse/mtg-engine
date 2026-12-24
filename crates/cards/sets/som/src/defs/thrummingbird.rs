use crate::ids::THRUMMINGBIRD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Thrummingbird: Flying
// Whenever this creature deals combat damage to a player, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRUMMINGBIRD,
        "Thrummingbird",
        "{1}{U}",
        &["Phyrexian", "Bird", "Horror"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::Proliferate,
        )
        .with_text("Whenever this creature deals combat damage to a player, proliferate."),
    )
}
