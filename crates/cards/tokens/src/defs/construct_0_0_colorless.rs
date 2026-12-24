use crate::helpers::count;
use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::target::ObjectFilter;

/// A 0/0 colorless Construct artifact creature token with "This creature gets
/// +1/+1 for each artifact you control."
pub fn token() -> CardDefinition {
    let artifacts = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control(),
        )
    };
    creature("Construct", &[], &["Construct"], 0, 0)
        .also_type(CardType::Artifact)
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: artifacts(),
            toughness: artifacts(),
        }))
}
