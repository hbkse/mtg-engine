use crate::helpers::*;
use crate::ids::MMMENON_UTHROS_EXILE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mm'menon, Uthros Exile: Flying
// Whenever an artifact you control enters, put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MMMENON_UTHROS_EXILE,
        "Mm'menon, Uthros Exile",
        "{1}{U}{R}",
        &["Jellyfish", "Advisor"],
        1,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            ),
            vec![TargetSpec::creature()],
            plus_counter(0),
        )
        .with_text(
            "Whenever an artifact you control enters, put a +1/+1 counter on target creature.",
        ),
    )
}
