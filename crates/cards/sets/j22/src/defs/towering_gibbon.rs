use crate::helpers::*;
use crate::ids::TOWERING_GIBBON;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Objects};

// Towering Gibbon: Reach
// Towering Gibbon's power is equal to the greatest mana value among creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TOWERING_GIBBON, "Towering Gibbon", "{3}{G}", &["Ape"], 0, 4)
        .star_pt(true, false)
        .with_keywords(&[Keyword::Reach])
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: Amount::Aggregate {
                    over: Objects::Matching(creatures_you_control()),
                    what: Aggregate::GreatestManaValue,
                },
                toughness: Amount::Fixed(4),
            },
        ))
}
