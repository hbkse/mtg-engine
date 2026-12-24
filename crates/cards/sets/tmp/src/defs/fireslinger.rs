use crate::ids::FIRESLINGER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Fireslinger: {T}: This creature deals 1 damage to any target and 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIRESLINGER,
        "Fireslinger",
        "{1}{R}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage_at_once(
                Objects::This,
                vec![
                    (DamageTo::Target(0), Amount::Fixed(1)),
                    (DamageTo::Players(PlayerRef::Controller), Amount::Fixed(1)),
                ],
            ),
        )
        .with_text("{T}: This creature deals 1 damage to any target and 1 damage to you."),
    )
}
