use crate::helpers::*;
use crate::ids::SPEAR_OF_HELIOD;
use mtg_engine_core::ability::{Ability, Cost, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{EventRole, ObjectFilter, Predicate, TargetSpec};

// Spear of Heliod: Creatures you control get +1/+1.
// {1}{W}{W}, {T}: Destroy target creature that dealt damage to you this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SPEAR_OF_HELIOD, "Spear of Heliod", "{1}{W}{W}")
        .legendary()
        .also_type(CardType::Artifact)
        .with_ability(Ability::anthem(creatures_you_control(), 1, 1))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{W}{W}"), Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::creature().with(
                    Predicate::EventsThisTurn {
                        event: Box::new(EventFilter::player_dealt_damage(Who::You, None)),
                        role: EventRole::Source,
                        min: 1,
                        max: None,
                        window: Window::ThisTurn,
                    },
                ))],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text(
                "{1}{W}{W}, {T}: Destroy target creature that dealt damage to you this turn.",
            ),
        )
}
