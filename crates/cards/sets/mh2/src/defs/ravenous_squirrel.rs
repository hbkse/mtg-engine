use crate::helpers::{artifact_or_creature, mana, plus_one_counter};
use crate::ids::RAVENOUS_SQUIRREL;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Ravenous Squirrel: Whenever you sacrifice an artifact or creature, put a +1/+1 counter on this creature.
// {1}{B}{G}, Sacrifice an artifact or creature: You gain 1 life and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAVENOUS_SQUIRREL,
        "Ravenous Squirrel",
        "{B/G}",
        &["Squirrel"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Sacrificed).by(Who::You).object(
                    ObjectFilter::in_zone(FilterZone::Any)
                        .any_type(&[CardType::Artifact, CardType::Creature]),
                ),
            ),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text(
            "Whenever you sacrifice an artifact or creature, put a +1/+1 counter on this creature.",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{B}{G}"),
                Cost::SacrificeMatching(artifact_or_creature().you_control()),
            ],
            vec![],
            Effect::seq(vec![Effect::gain_life(1), Effect::draw(1)]),
        )
        .with_text(
            "{1}{B}{G}, Sacrifice an artifact or creature: You gain 1 life and draw a card.",
        ),
    )
}
