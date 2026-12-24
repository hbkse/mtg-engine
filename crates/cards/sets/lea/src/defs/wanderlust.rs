use crate::ids::WANDERLUST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Wanderlust: Enchant creature
// At the beginning of the upkeep of enchanted creature's controller, this Aura deals 1 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::aura(WANDERLUST, "Wanderlust", "{2}{G}", ObjectFilter::creature()).with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::StepBegan)
                    .with(EventPredicate::Step(Step::Upkeep))
                    .with(EventPredicate::PlayerIs(PlayerRef::ControllerOfAttached)),
            ),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Triggering),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of the upkeep of enchanted creature's controller, this Aura deals 1 damage to that player."),
    )
}
