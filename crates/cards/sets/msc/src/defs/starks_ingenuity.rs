use crate::helpers::*;
use crate::ids::STARKS_INGENUITY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Stark's Ingenuity: Enchant creature you control
// When this Aura enters, you may pay {X}. If you do, draw X cards.
// Whenever you draw a card, put a +1/+1 counter on enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        STARKS_INGENUITY,
        "Stark's Ingenuity",
        "{2}{U}",
        ObjectFilter::creature().you_control(),
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            // X is chosen as it resolves (107.3f); it can be 0.
            Effect::ChooseNumber { min: 0, max: None },
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::ManaAmount {
                    amount: Amount::ChosenNumber,
                },
                then: Some(Box::new(Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::ChosenNumber,
                })),
                otherwise: None,
            },
        ]))
        .with_text("When this Aura enters, you may pay {X}. If you do, draw X cards."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, None),
            vec![],
            plus_one_counter(Objects::Attached),
        )
        .with_text("Whenever you draw a card, put a +1/+1 counter on enchanted creature."),
    )
}
