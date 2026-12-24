use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

/// "A 1/1 colorless Drone artifact creature token with flying and \"This
/// token can block only creatures with flying.\""
pub fn token() -> CardDefinition {
    creature("Drone", &[], &["Drone"], 1, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Flying])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::can_block_only(ObjectFilter::creature().with_keyword(Flying)),
        }))
}
