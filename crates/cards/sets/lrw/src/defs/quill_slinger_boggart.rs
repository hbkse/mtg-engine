use crate::ids::QUILL_SLINGER_BOGGART;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Quill-Slinger Boggart: Whenever a player casts a Kithkin spell, you may have target player lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUILL_SLINGER_BOGGART,
        "Quill-Slinger Boggart",
        "{3}{B}",
        &["Goblin", "Warrior"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell().subtype("Kithkin")),
            vec![TargetSpec::player()],
            Effect::Optional {
                effect: Box::new(Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Fixed(1),
                }),
            },
        )
        .with_text(
            "Whenever a player casts a Kithkin spell, you may have target player lose 1 life.",
        ),
    )
}
