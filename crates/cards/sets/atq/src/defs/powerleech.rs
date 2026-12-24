use crate::ids::POWERLEECH;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Powerleech: Whenever an artifact an opponent controls becomes tapped or an opponent activates an artifact's ability without {T} in its activation cost, you gain 1 life.
pub fn card() -> CardDefinition {
    let artifact = || ObjectFilter::permanent().with_type(CardType::Artifact);
    CardDefinition::enchantment(POWERLEECH, "Powerleech", "{G}{G}").with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::becomes_tapped(artifact().opponent_controls()),
                // Mana abilities too: the text doesn't leave them out.
                Trigger::On(
                    EventFilter::new(EventKind::AbilityActivated)
                        .by(Who::Opponent)
                        .object(artifact())
                        .with(EventPredicate::TapInCost(false))
                        .with(EventPredicate::IncludingManaAbilities),
                ),
            ]),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever an artifact an opponent controls becomes tapped or an opponent activates an artifact's ability without {T} in its activation cost, you gain 1 life."),
    )
}
