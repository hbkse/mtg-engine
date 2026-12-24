use crate::ids::FORERUNNER_OF_THE_LEGION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Forerunner of the Legion: When this creature enters, you may search your library for a Vampire card, reveal it, then shuffle and put that card on top.
// Whenever another Vampire you control enters, target creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FORERUNNER_OF_THE_LEGION,
        "Forerunner of the Legion",
        "{2}{W}",
        &["Vampire", "Knight"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::search_library(
                ObjectFilter::card_in_library().subtype("Vampire"),
                1,
                CardDestination::TopOfLibrary,
                )),
            },
        )
        .with_text("When this creature enters, you may search your library for a Vampire card, reveal it, then shuffle and put that card on top."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .subtype("Vampire")
                    .you_control()
                    .other(),
            ),
            vec![TargetSpec::creature()],
            Effect::pump(0, 1, 1),
        )
        .with_text("Whenever another Vampire you control enters, target creature gets +1/+1 until end of turn."),
    )
}
