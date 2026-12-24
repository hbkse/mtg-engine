use crate::helpers::*;
use crate::ids::GANDALF_WHITE_RIDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Gandalf, White Rider: Vigilance
// Whenever you cast a spell, creatures you control get +1/+0 until end of turn. Scry 1.
// When Gandalf dies, you may put it into its owner's library fifth from the top.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GANDALF_WHITE_RIDER,
        "Gandalf, White Rider",
        "{3}{W}",
        &["Avatar", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell()),
            vec![],
            Effect::seq(vec![pump_team(1, 0), Effect::scry(1)]),
        )
        .with_text(
            "Whenever you cast a spell, creatures you control get +1/+0 until end of turn. Scry 1.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::PutIntoLibrary {
                    what: Objects::Triggering,
                    position: LibraryPosition::NthFromTop(5),
                }),
            },
        )
        .with_text(
            "When Gandalf dies, you may put it into its owner's library fifth from the top.",
        ),
    )
}
