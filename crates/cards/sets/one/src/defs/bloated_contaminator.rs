use crate::ids::BLOATED_CONTAMINATOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Bloated Contaminator: Trample
// Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
// Whenever this creature deals combat damage to a player, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOATED_CONTAMINATOR,
        "Bloated Contaminator",
        "{2}{G}",
        &["Phyrexian", "Beast"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::toxic(1))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::Proliferate,
        )
        .with_text("Whenever this creature deals combat damage to a player, proliferate."),
    )
}
