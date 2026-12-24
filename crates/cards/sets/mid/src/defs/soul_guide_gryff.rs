use crate::ids::SOUL_GUIDE_GRYFF;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Soul-Guide Gryff: Flying
// When this creature enters, exile up to one target card from a graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOUL_GUIDE_GRYFF,
        "Soul-Guide Gryff",
        "{4}{W}",
        &["Hippogriff", "Spirit"],
        3,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard()).optional()],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("When this creature enters, exile up to one target card from a graveyard."),
    )
}
