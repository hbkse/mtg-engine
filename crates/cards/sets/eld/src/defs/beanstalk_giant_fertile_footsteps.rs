use crate::helpers::*;
use crate::ids::BEANSTALK_GIANT_FERTILE_FOOTSTEPS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::target::ObjectFilter;

// Beanstalk Giant: Beanstalk Giant's power and toughness are each equal to the number of lands you control.
// // Fertile Footsteps: Search your library for a basic land card, put it onto the battlefield, then shuffle. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    let lands = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )
    };
    CardDefinition::creature(
        BEANSTALK_GIANT_FERTILE_FOOTSTEPS,
        "Beanstalk Giant",
        "{6}{G}",
        &["Giant"],
        0,
        0,
    )
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: lands(),
            toughness: lands(),
        },
    ))
    .with_adventure(
        CardDefinition::sorcery(
            BEANSTALK_GIANT_FERTILE_FOOTSTEPS,
            "Fertile Footsteps",
            "{2}{G}",
        )
        .with_subtypes(&["Adventure"])
        .spell(vec![], search_basic_lands(1, CardDestination::Battlefield)),
    )
}
