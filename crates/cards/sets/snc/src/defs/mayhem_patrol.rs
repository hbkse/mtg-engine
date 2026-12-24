use crate::ids::MAYHEM_PATROL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Mayhem Patrol: Menace (This creature can't be blocked except by two or more creatures.)
// Whenever this creature attacks, target creature gets +1/+0 until end of turn.
// Blitz {1}{R} (If you cast this spell for its blitz cost, it gains haste and "When this creature dies, draw a card." Sacrifice it at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAYHEM_PATROL,
        "Mayhem Patrol",
        "{1}{R}",
        &["Devil", "Warrior"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("Whenever this creature attacks, target creature gets +1/+0 until end of turn."),
    )
    .blitz("{1}{R}")
}
