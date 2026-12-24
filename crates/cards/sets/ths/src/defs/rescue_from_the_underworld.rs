use crate::helpers::*;
use crate::ids::RESCUE_FROM_THE_UNDERWORLD;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// Rescue from the Underworld: As an additional cost to cast this spell, sacrifice a creature.
// Choose target creature card in your graveyard. Return that card and the sacrificed card to the battlefield under your control at the beginning of your next upkeep. Exile Rescue from the Underworld.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        RESCUE_FROM_THE_UNDERWORLD,
        "Rescue from the Underworld",
        "{4}{B}",
    )
    .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
        creatures_you_control(),
    )))
    .spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard())],
        Effect::seq(vec![
            // Rule 603.7c: the delayed trigger refers to the chosen card and the sacrificed one.
            Effect::Delayed {
                at: DelayedAt::NextTime(Box::new(Trigger::your_upkeep())),
                effect: Box::new(Effect::seq(vec![
                    Effect::put_onto_battlefield(Objects::Target(0)),
                    Effect::put_onto_battlefield(Objects::PaidForCost),
                ])),
                targets: vec![],
                this_turn: false,
            },
            // Exiled as it resolves, not when the delayed trigger does.
            Effect::exile(Objects::This),
        ]),
    )
}
