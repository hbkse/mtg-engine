use crate::helpers::artifacts_you_control;
use crate::ids::FILIGREE_ATTENDANT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;

// Filigree Attendant: Flying
// Filigree Attendant's power is equal to the number of artifacts you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FILIGREE_ATTENDANT,
        "Filigree Attendant",
        "{2}{U}{U}",
        &["Homunculus"],
        0,
        3,
    )
    .also_type(CardType::Artifact)
    .star_pt(true, false)
    .with_keywords(&[Keyword::Flying])
    // Rule 604.3: a characteristic-defining ability, in every zone.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: artifacts_you_control(),
            toughness: Amount::Fixed(3),
        },
    ))
}
