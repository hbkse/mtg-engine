use crate::ids::FURYSTOKE_GIANT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Furystoke Giant: When this creature enters, other creatures you control gain "{T}: This creature deals 2 damage to any target" until end of turn.
// Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FURYSTOKE_GIANT,
        "Furystoke Giant",
        "{3}{R}{R}",
        &["Giant", "Warrior"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::gain_ability(
            // Rule 611.2c: the creatures that are there as this resolves.
            Objects::Matching(ObjectFilter::creature().you_control().other()),
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::any_target()],
                Effect::damage(2, 0),
            )
            .with_text("{T}: This creature deals 2 damage to any target."),
        ))
        .with_text("When this creature enters, other creatures you control gain \"{T}: This creature deals 2 damage to any target\" until end of turn."),
    )
    .with_ability(Ability::persist())
}
