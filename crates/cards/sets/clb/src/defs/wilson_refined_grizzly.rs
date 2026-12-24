use crate::helpers::*;
use crate::ids::WILSON_REFINED_GRIZZLY;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Wilson, Refined Grizzly: This spell can't be countered.
// Reach, vigilance, trample
// Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// Choose a Background (You can have a Background as a second commander.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILSON_REFINED_GRIZZLY,
        "Wilson, Refined Grizzly",
        "{1}{G}",
        &["Bear", "Warrior"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_keywords(&[
        Keyword::Reach,
        Keyword::Vigilance,
        Keyword::Trample,
        Keyword::ChooseABackground,
    ])
    .with_ability(Ability::ward("{2}", 0))
}
