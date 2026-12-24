use crate::ids::AETHERFLUX_RESERVOIR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Aetherflux Reservoir: Whenever you cast a spell, you gain 1 life for each spell you've cast this turn.
// Pay 50 life: This artifact deals 50 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(AETHERFLUX_RESERVOIR, "Aetherflux Reservoir", "{4}")
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell()),
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::CountEvents {
                        event: EventFilter::cast(Who::You, ObjectFilter::spell()),
                        window: Window::ThisTurn,
                    },
                },
            )
            .with_text(
                "Whenever you cast a spell, you gain 1 life for each spell you've cast this turn.",
            ),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::PayLife(50)],
                vec![TargetSpec::any_target()],
                Effect::damage(50, 0),
            )
            .with_text("Pay 50 life: This artifact deals 50 damage to any target."),
        )
}
