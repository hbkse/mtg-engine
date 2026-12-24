use crate::helpers::*;
use crate::ids::SURGE_TO_VICTORY;
use mtg_engine_core::ability::{DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;
// Surge to Victory: Exile target instant or sorcery card from your graveyard. Creatures you control get +X/+0 until end of turn, where X is that card's mana value. Whenever a creature you control deals combat damage to a player this turn, copy the exiled card. You may cast the copy without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SURGE_TO_VICTORY, "Surge to Victory", "{4}{R}{R}").spell(
        vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            pump_all(
                creatures_you_control(),
                Amount::Aggregate {
                    over: Objects::named("exiled"),
                    what: Aggregate::TotalManaValue,
                },
            ),
            // Rule 603.7b: each time, for the rest of the turn; 707.12: the
            // copy is cast as that ability resolves.
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::deals_damage(
                    creatures_you_control(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ))),
                Effect::cast_copy_of(Objects::named("exiled"), true),
            ),
        ]),
    )
}
