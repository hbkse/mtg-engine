use crate::helpers::*;
use crate::ids::CROOKED_SCALES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Crooked Scales: {4}, {T}: Flip a coin. If you win the flip, destroy target creature an opponent controls. If you lose the flip, destroy target creature you control unless you pay {3} and repeat this process.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CROOKED_SCALES, "Crooked Scales", "{4}").with_ability(
    Ability::activated(vec![mana("{4}"), Cost::Tap],
        vec![TargetSpec::object(ObjectFilter::creature().opponent_controls()), TargetSpec::object(creatures_you_control())],
        // Rule 608.2c: the same targets each time.
        Effect::Process(Box::new(Effect::flip_coin(
            Some(Effect::Destroy(Objects::Target(0))),
            Some(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana { mana: cost("{3}"), life: 0 },
                then: Some(Box::new(Effect::RepeatProcess)),
                otherwise: Some(Box::new(Effect::Destroy(Objects::Target(1)))),
            })))))
    .with_text("{4}, {T}: Flip a coin. If you win the flip, destroy target creature an opponent controls. If you lose the flip, destroy target creature you control unless you pay {3} and repeat this process."))
}
