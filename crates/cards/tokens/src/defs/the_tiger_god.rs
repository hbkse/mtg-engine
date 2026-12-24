use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

/// The Tiger God: a legendary 4/4 green Cat God with "The Tiger God can't
/// be blocked by more than one creature."
pub fn token() -> CardDefinition {
    creature("The Tiger God", &[Color::Green], &["Cat", "God"], 4, 4)
        .legendary()
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::MaxBlockers(1),
        }))
}
