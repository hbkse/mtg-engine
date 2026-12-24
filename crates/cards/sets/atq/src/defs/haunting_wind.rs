use crate::ids::HAUNTING_WIND;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, That};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Haunting Wind: Whenever an artifact becomes tapped or a player activates an artifact's ability without {T} in its activation cost, this enchantment deals 1 damage to that artifact's controller.
pub fn card() -> CardDefinition {
    let artifact = || ObjectFilter::permanent().with_type(CardType::Artifact);
    CardDefinition::enchantment(HAUNTING_WIND, "Haunting Wind", "{3}{B}").with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::becomes_tapped(artifact()),
                // Mana abilities too: the text doesn't leave them out.
                Trigger::On(
                    EventFilter::new(EventKind::AbilityActivated)
                        .by(Who::Any)
                        .object(artifact())
                        .with(EventPredicate::TapInCost(false))
                        .with(EventPredicate::IncludingManaAbilities),
                ),
            ]),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever an artifact becomes tapped or a player activates an artifact's ability without {T} in its activation cost, this enchantment deals 1 damage to that artifact's controller."),
    )
}
