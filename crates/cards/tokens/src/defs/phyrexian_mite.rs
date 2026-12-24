use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

/// A 1/1 colorless Phyrexian Mite artifact creature token with toxic 1 and
/// "This creature can't block."
pub fn token() -> CardDefinition {
    creature("Phyrexian Mite", &[], &["Phyrexian", "Mite"], 1, 1)
        .also_type(CardType::Artifact)
        .with_ability(Ability::toxic(1))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        }))
}
