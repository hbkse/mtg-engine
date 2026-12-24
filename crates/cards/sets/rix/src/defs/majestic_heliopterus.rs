use crate::ids::MAJESTIC_HELIOPTERUS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Majestic Heliopterus: Flying
// Whenever this creature attacks, another target Dinosaur you control gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAJESTIC_HELIOPTERUS,
        "Majestic Heliopterus",
        "{3}{W}",
        &["Dinosaur"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .subtype("Dinosaur")
                    .you_control()
                    .other(),
            )],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text("Whenever this creature attacks, another target Dinosaur you control gains flying until end of turn."),
    )
}
