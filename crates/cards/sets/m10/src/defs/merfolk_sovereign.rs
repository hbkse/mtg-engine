use crate::ids::MERFOLK_SOVEREIGN;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Merfolk Sovereign: Other Merfolk creatures you control get +1/+1.
// {T}: Target Merfolk creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERFOLK_SOVEREIGN,
        "Merfolk Sovereign",
        "{1}{U}{U}",
        &["Merfolk", "Noble"],
        2,
        2,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::creature()
            .subtype("Merfolk")
            .you_control()
            .other(),
        1,
        1,
    ))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().subtype("Merfolk"),
            )],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("{T}: Target Merfolk creature can't be blocked this turn."),
    )
}
