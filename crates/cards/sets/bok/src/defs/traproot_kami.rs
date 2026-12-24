use crate::helpers::*;
use crate::ids::TRAPROOT_KAMI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Traproot Kami: Defender; reach (This creature can block creatures with flying.)
// Traproot Kami's toughness is equal to the number of Forests on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TRAPROOT_KAMI, "Traproot Kami", "{G}", &["Spirit"], 0, 0)
        .with_keywords(&[Keyword::Defender, Keyword::Reach])
        .star_pt(false, true)
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: Amount::Fixed(0),
                toughness: count(ObjectFilter::permanent().subtype("Forest")),
            },
        ))
}
