use crate::helpers::*;
use crate::ids::SHINECHASER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Shinechaser: Flying, vigilance
// This creature gets +1/+1 as long as you control an artifact.
// This creature gets +1/+1 as long as you control an enchantment.
pub fn card() -> CardDefinition {
    let bonus = || StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: mtg_engine_core::effect::Amount::Fixed(1),
        toughness: mtg_engine_core::effect::Amount::Fixed(1),
    };
    CardDefinition::creature(SHINECHASER, "Shinechaser", "{1}{W}{U}", &["Faerie"], 1, 1)
        .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
        .with_ability(Ability::as_long_as(
            control_at_least(ObjectFilter::permanent().with_type(CardType::Artifact), 1),
            bonus(),
        ))
        .with_ability(Ability::as_long_as(
            control_at_least(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
                1,
            ),
            bonus(),
        ))
}
