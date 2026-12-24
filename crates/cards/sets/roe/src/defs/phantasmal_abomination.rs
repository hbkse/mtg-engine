use crate::ids::PHANTASMAL_ABOMINATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Phantasmal Abomination: Defender
// When this creature becomes the target of a spell or ability, sacrifice it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHANTASMAL_ABOMINATION,
        "Phantasmal Abomination",
        "{1}{U}{U}",
        &["Illusion"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::triggered(
            Trigger::targeted(ObjectFilter::attached_self(), Who::Any),
            vec![],
            Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
        )
        .with_text("When this creature becomes the target of a spell or ability, sacrifice it."),
    )
}
