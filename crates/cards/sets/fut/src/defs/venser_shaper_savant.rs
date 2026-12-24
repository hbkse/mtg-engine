use crate::ids::VENSER_SHAPER_SAVANT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Venser, Shaper Savant: Flash (You may cast this spell any time you could cast an instant.)
// When Venser enters, return target spell or permanent to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENSER_SHAPER_SAVANT,
        "Venser, Shaper Savant",
        "{2}{U}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::in_zone(FilterZone::Any)
                    .any_of(vec![ObjectFilter::permanent(), ObjectFilter::spell()]),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When Venser enters, return target spell or permanent to its owner's hand."),
    )
}
