use crate::helpers::*;
use crate::ids::DONATELLO_WAY_WITH_MACHINES;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Donatello, Way with Machines: Flying
// Whenever an artifact you control enters, put a +1/+1 counter on Donatello.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DONATELLO_WAY_WITH_MACHINES,
        "Donatello, Way with Machines",
        "{2}{U}",
        &["Mutant", "Ninja", "Turtle"],
        1,
        2,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            ),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever an artifact you control enters, put a +1/+1 counter on Donatello."),
    )
}
