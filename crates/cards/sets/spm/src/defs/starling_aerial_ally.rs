use crate::ids::STARLING_AERIAL_ALLY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Starling, Aerial Ally: Flying
// When Starling enters, another target creature you control gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STARLING_AERIAL_ALLY,
        "Starling, Aerial Ally",
        "{4}{W}",
        &["Human", "Hero"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().you_control().other()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text(
            "When Starling enters, another target creature you control gains flying until end of turn.",
        ),
    )
}
