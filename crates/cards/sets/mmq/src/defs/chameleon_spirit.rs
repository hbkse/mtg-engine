use crate::helpers::*;
use crate::ids::CHAMELEON_SPIRIT;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Chameleon Spirit: As this creature enters, choose a color.
// Chameleon Spirit's power and toughness are each equal to the number of permanents of the chosen color your opponents control.
pub fn card() -> CardDefinition {
    let theirs = || count(ObjectFilter::permanent().chosen_color().opponent_controls());
    CardDefinition::creature(
        CHAMELEON_SPIRIT,
        "Chameleon Spirit",
        "{3}{U}",
        &["Illusion", "Spirit"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: theirs(),
            toughness: theirs(),
        },
    ))
}
