use crate::ids::ARTIFACT_POSSESSION;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, That};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Artifact Possession: Enchant artifact
// Whenever enchanted artifact becomes tapped or a player activates an ability of enchanted artifact without {T} in its activation cost, this Aura deals 2 damage to that artifact's controller.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ARTIFACT_POSSESSION,
        "Artifact Possession",
        "{2}{B}",
        ObjectFilter::permanent().with_type(CardType::Artifact),
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::becomes_tapped(ObjectFilter::attached()),
                // Mana abilities too: the text doesn't leave them out.
                Trigger::On(
                    EventFilter::new(EventKind::AbilityActivated)
                        .by(Who::Any)
                        .object(ObjectFilter::attached())
                        .with(EventPredicate::TapInCost(false))
                        .with(EventPredicate::IncludingManaAbilities),
                ),
            ]),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
                amount: Amount::Fixed(2),
            },
        )
        .with_text("Whenever enchanted artifact becomes tapped or a player activates an ability of enchanted artifact without {T} in its activation cost, this Aura deals 2 damage to that artifact's controller."),
    )
}
