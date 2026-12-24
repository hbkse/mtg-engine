use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

/// A 1/1 blue Faerie creature token named Cloud Sprite with flying and "This
/// creature can block only creatures with flying."
pub fn token() -> CardDefinition {
    creature("Cloud Sprite", &[Color::Blue], &["Faerie"], 1, 1)
        .with_keywords(&[Flying])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::can_block_only(ObjectFilter::creature().with_keyword(Flying)),
        }))
}
