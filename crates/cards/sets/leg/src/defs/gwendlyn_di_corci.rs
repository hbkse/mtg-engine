use crate::ids::GWENDLYN_DI_CORCI;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Gwendlyn Di Corci: {T}: Target player discards a card at random. Activate only during your turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GWENDLYN_DI_CORCI,
        "Gwendlyn Di Corci",
        "{U}{B}{B}{R}",
        &["Human", "Rogue"],
        3,
        5,
    )
    .legendary()
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::YourTurn),
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![TargetSpec::player()],
                Effect::DiscardAtRandom {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(1),
                },
            )
        })
        .with_text("{T}: Target player discards a card at random. Activate only during your turn."),
    )
}
