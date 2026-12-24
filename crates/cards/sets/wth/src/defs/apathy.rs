use crate::ids::APATHY;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Apathy: Enchant creature
// Enchanted creature doesn't untap during its controller's untap step.
// At the beginning of the upkeep of enchanted creature's controller, that player may discard a card at random. If the player does, untap that creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(APATHY, "Apathy", "{U}", ObjectFilter::creature())
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::DoesntUntap,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins_of(Step::Upkeep, PlayerRef::ControllerOfAttached),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Triggering,
                    cost: ResolutionCost::DiscardAtRandom { count: 1 },
                    then: Some(Box::new(Effect::Untap(Objects::Attached))),
                    otherwise: None,
                },
            )
            .with_text("At the beginning of the upkeep of enchanted creature's controller, that player may discard a card at random. If the player does, untap that creature."),
        )
}
