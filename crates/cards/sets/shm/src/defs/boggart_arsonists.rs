use crate::helpers::*;
use crate::ids::BOGGART_ARSONISTS;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Boggart Arsonists: Plainswalk (This creature can't be blocked as long as defending player controls a Plains.)
// {2}{R}, Sacrifice this creature: Destroy target Scarecrow or Plains.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOGGART_ARSONISTS,
        "Boggart Arsonists",
        "{2}{R}",
        &["Goblin", "Rogue"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Plainswalk])
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}"), Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .subtype("Scarecrow")
                    .subtype("Plains"),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{2}{R}, Sacrifice this creature: Destroy target Scarecrow or Plains."),
    )
}
