use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

/// A 1/1 red Goblin creature token with "Creatures you control attack each
/// combat if able."
pub fn token() -> CardDefinition {
    creature("Goblin", &[Color::Red], &["Goblin"], 1, 1).with_ability(Ability::Static(
        StaticAbility::Restriction {
            filter: ObjectFilter::creature().you_control(),
            restriction: Restriction::AttacksEachCombatIfAble,
        },
    ))
}
