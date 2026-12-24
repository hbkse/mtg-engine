use crate::ids::SHIMMER_MYR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Shimmer Myr: Flash
// You may cast artifact spells as though they had flash.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHIMMER_MYR, "Shimmer Myr", "{3}", &["Myr"], 2, 2)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flash])
        .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
            spells: ObjectFilter::spell().with_type(CardType::Artifact),
        }))
}
