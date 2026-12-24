use crate::ids::MINION_OF_THE_WASTES;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Minion of the Wastes: Trample
// As this creature enters, pay any amount of life.
// Minion of the Wastes's power and toughness are each equal to the life paid as it entered.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINION_OF_THE_WASTES,
        "Minion of the Wastes",
        "{3}{B}{B}{B}",
        &["Minion"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::PayAnyLife))
    // Rule 607.2g: linked to the ability above.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: Amount::LifePaidAsEntered,
            toughness: Amount::LifePaidAsEntered,
        },
    ))
}
