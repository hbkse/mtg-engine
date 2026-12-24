use crate::helpers::*;
use crate::ids::BRIMSTONE_VANDAL;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Brimstone Vandal: Menace
// If it's neither day nor night, it becomes day as this creature enters.
// Whenever day becomes night or night becomes day, this creature deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRIMSTONE_VANDAL,
        "Brimstone Vandal",
        "{2}{R}",
        &["Devil"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::Static(StaticAbility::AsEntersEffect {
        effect: Box::new(Effect::becomes_day_if_neither()),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::day_night_changes(),
            vec![],
            damage_each_opponent(1),
        )
        .with_text("Whenever day becomes night or night becomes day, this creature deals 1 damage to each opponent."),
    )
}
