use crate::ids::COURTLY_PROVOCATEUR;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Courtly Provocateur: {T}: Target creature attacks this turn if able.
// {T}: Target creature blocks this turn if able.
// Rules 508.1d / 509.1c: requirements from resolved effects.
pub fn card() -> CardDefinition {
    let tap_target = |restriction, text: &str| {
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), restriction),
        )
        .with_text(text)
    };
    CardDefinition::creature(
        COURTLY_PROVOCATEUR,
        "Courtly Provocateur",
        "{2}{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(tap_target(
        Restriction::attacks_this_turn_if_able(),
        "{T}: Target creature attacks this turn if able.",
    ))
    .with_ability(tap_target(
        Restriction::BlocksIfAble,
        "{T}: Target creature blocks this turn if able.",
    ))
}
