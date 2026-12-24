use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::{Flying, Indestructible};
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

/// The Void: a legendary 5/5 black Horror Villain with flying,
/// indestructible and "The Void attacks each combat if able."
pub fn token() -> CardDefinition {
    creature("The Void", &[Color::Black], &["Horror", "Villain"], 5, 5)
        .legendary()
        .with_keywords(&[Flying, Indestructible])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::AttacksEachCombatIfAble,
        }))
}
