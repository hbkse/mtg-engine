use crate::ids::RAKDOS_ICKSPITTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Rakdos Ickspitter: {T}: This creature deals 1 damage to target creature and that creature's controller loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAKDOS_ICKSPITTER,
        "Rakdos Ickspitter",
        "{1}{B}{R}",
        &["Thrull"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::damage(1, 0),
                Effect::LoseLife {
                    player: PlayerRef::ControllerOfTarget(0),
                    amount: Amount::Fixed(1),
                },
            ]),
        )
        .with_text("{T}: This creature deals 1 damage to target creature and that creature's controller loses 1 life."),
    )
}
