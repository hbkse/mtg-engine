use crate::ids::NIGHTHAWK_SCAVENGER;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Nighthawk Scavenger: Flying, deathtouch, lifelink
// Nighthawk Scavenger's power is equal to 1 plus the number of card types among cards in your opponents' graveyards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHTHAWK_SCAVENGER,
        "Nighthawk Scavenger",
        "{1}{B}{B}",
        &["Vampire", "Rogue"],
        0,
        3,
    )
    .star_pt(true, false)
    .with_keywords(&[Flying, Deathtouch, Lifelink])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: Amount::Plus(
                Box::new(Amount::Aggregate {
                    over: Objects::Matching(
                        ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::Opponent),
                    ),
                    what: Aggregate::DistinctCardTypes,
                }),
                1,
            ),
            toughness: Amount::Fixed(3),
        },
    ))
}
