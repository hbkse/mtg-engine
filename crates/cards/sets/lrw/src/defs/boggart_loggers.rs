use crate::helpers::*;
use crate::ids::BOGGART_LOGGERS;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Boggart Loggers: Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
// {2}{B}, Sacrifice this creature: Destroy target Treefolk or Forest.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOGGART_LOGGERS,
        "Boggart Loggers",
        "{2}{B}",
        &["Goblin", "Rogue"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Forestwalk])
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}"), Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .subtype("Treefolk")
                    .subtype("Forest"),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{2}{B}, Sacrifice this creature: Destroy target Treefolk or Forest."),
    )
}
