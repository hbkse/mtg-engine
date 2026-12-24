use crate::ids::KROND_THE_DAWN_CLAD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Krond the Dawn-Clad: Flying, vigilance
// Whenever Krond attacks, if it's enchanted, exile target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KROND_THE_DAWN_CLAD,
        "Krond the Dawn-Clad",
        "{G}{G}{G}{W}{W}{W}",
        &["Archon"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().enchanted(true),
            },
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("Whenever Krond attacks, if it's enchanted, exile target permanent."),
    )
}
