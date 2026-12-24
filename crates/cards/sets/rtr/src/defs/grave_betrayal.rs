use crate::helpers::*;
use crate::ids::GRAVE_BETRAYAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Grave Betrayal: Whenever a creature you don't control dies, return it to the battlefield under your control with an additional +1/+1 counter on it at the beginning of the next end step. That creature is a black Zombie in addition to its other colors and types.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GRAVE_BETRAYAL, "Grave Betrayal", "{5}{B}{B}").with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().opponent_controls()),
            vec![],
            at_next_end_step(Effect::seq(vec![
                // Rule 611.2e: it's black and a Zombie as it enters.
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
                    counters: vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(1))],
                    under: None,
                    attached_to: None,
                },
            ])),
        )
        .with_text("Whenever a creature you don't control dies, return it to the battlefield under your control with an additional +1/+1 counter on it at the beginning of the next end step. That creature is a black Zombie in addition to its other colors and types."),
    )
}
