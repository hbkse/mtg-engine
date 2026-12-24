use crate::helpers::count;
use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

/// A colorless Sculpture artifact creature token with "This token's power
/// and toughness are each equal to the number of Sculptures you control."
pub fn token() -> CardDefinition {
    let sculptures = || count(ObjectFilter::permanent().subtype("Sculpture").you_control());
    creature("Sculpture", &[], &["Sculpture"], 0, 0)
        .also_type(CardType::Artifact)
        .star_pt(true, true)
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: sculptures(),
                toughness: sculptures(),
            },
        ))
}
