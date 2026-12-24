use crate::ids::HAMMERHEIM_DEADEYE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hammerheim Deadeye: Echo {5}{R} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// When this creature enters, destroy target creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAMMERHEIM_DEADEYE,
        "Hammerheim Deadeye",
        "{3}{R}",
        &["Giant", "Warrior"],
        3,
        3,
    )
    .with_ability(Ability::echo("{5}{R}"))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target creature with flying."),
    )
}
