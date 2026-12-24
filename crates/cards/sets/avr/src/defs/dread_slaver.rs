use crate::ids::DREAD_SLAVER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, Predicate, SourceRelation};

// Dread Slaver: Whenever a creature dealt damage by this creature this turn dies, return it to the battlefield under your control. That creature is a black Zombie in addition to its other colors and types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DREAD_SLAVER, "Dread Slaver", "{3}{B}{B}", &["Zombie", "Horror"], 3, 5)
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature().with(Predicate::Source(SourceRelation::DamagedByIt))),
                vec![],
                Effect::seq(vec![
                    Effect::EntersWith {
                        what: Objects::Triggering,
                        changes: CharacteristicChanges {
                            add_colors: vec![Color::Black],
                            add_subtypes: vec!["Zombie".to_string()],
                            ..Default::default()
                        },
                    },
                    Effect::PutOntoBattlefield {
                        what: Objects::Triggering,
                        owner_controls: false,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    },
                ]),
            )
            .with_text("Whenever a creature dealt damage by this creature this turn dies, return it to the battlefield under your control. That creature is a black Zombie in addition to its other colors and types."),
        )
}
