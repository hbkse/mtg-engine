use crate::helpers::*;
use crate::ids::ATTACK_IN_THE_BOX;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Attack-in-the-Box: Whenever this creature attacks, you may have it get +4/+0 until end of turn. If you do, sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ATTACK_IN_THE_BOX,
        "Attack-in-the-Box",
        "{3}",
        &["Toy"],
        2,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::pump_self(4, 0),
                    at_next_end_step(Effect::sacrifice(Objects::This)),
                ])),
            },
        )
        .with_text("Whenever this creature attacks, you may have it get +4/+0 until end of turn. If you do, sacrifice it at the beginning of the next end step."),
    )
}
