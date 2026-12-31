use crate::ids::CAVALRY_PEGASUS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Cavalry Pegasus: Flying
// Whenever this creature attacks, each attacking Human gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAVALRY_PEGASUS,
        "Cavalry Pegasus",
        "{1}{W}",
        &["Pegasus"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::gain_keyword(
                Objects::Matching(ObjectFilter::permanent().subtype("Human").attacking()),
                Keyword::Flying,
            ),
        )
        .with_text(
            "Whenever this creature attacks, each attacking Human gains flying until end of turn.",
        ),
    )
}
