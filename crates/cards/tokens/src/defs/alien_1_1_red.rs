use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

/// "A 1/1 red Alien creature token with haste and \"This token attacks each
/// combat if able.\""
pub fn token() -> CardDefinition {
    creature("Alien", &[Color::Red], &["Alien"], 1, 1)
        .with_keywords(&[Haste])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::AttacksEachCombatIfAble,
        }))
}
