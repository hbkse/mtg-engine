use crate::ids::ARMORY_AUTOMATON;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Armory Automaton: Whenever this creature enters or attacks, you may attach any number of target Equipment to it. (Control of the Equipment doesn't change.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARMORY_AUTOMATON,
        "Armory Automaton",
        "{3}",
        &["Construct"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![TargetSpec::object(ObjectFilter::permanent().subtype("Equipment")).any_number()],
            // Ruling: all of them or none.
            Effect::Optional {
                effect: Box::new(Effect::Attach {
                    what: Objects::EachTarget,
                    to: Objects::This,
                }),
            },
        )
        .with_text(
            "Whenever this creature enters or attacks, you may attach any number of target Equipment to it. (Control of the Equipment doesn't change.)",
        ),
    )
}
