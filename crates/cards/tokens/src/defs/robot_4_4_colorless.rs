use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::target::ObjectFilter;

/// A 4/4 colorless Robot artifact creature token with "This token can't block."
pub fn token() -> CardDefinition {
    creature("Robot", &[], &["Robot"], 4, 4)
        .also_type(CardType::Artifact)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        }))
}
