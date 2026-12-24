use crate::helpers::*;
use crate::ids::SKYSHROUD_WAR_BEAST;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Skyshroud War Beast: Trample
// As this creature enters, choose an opponent.
// Skyshroud War Beast's power and toughness are each equal to the number of nonbasic lands the chosen player controls.
pub fn card() -> CardDefinition {
    let nonbasic = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .not_supertype(Supertype::Basic)
                .controlled_by(ControllerFilter::ChosenPlayer),
        )
    };
    CardDefinition::creature(
        SKYSHROUD_WAR_BEAST,
        "Skyshroud War Beast",
        "{1}{G}",
        &["Beast"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Opponent))
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: nonbasic(),
            toughness: nonbasic(),
        },
    ))
}
