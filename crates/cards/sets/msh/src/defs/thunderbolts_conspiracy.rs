use crate::helpers::*;
use crate::ids::THUNDERBOLTS_CONSPIRACY;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Thunderbolts Conspiracy: Flash
// Whenever a Villain you control dies, return it to the battlefield under its owner's control with a finality counter on it. That creature is a Hero in addition to its other types. (If a creature with a finality counter on it would die, exile it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(THUNDERBOLTS_CONSPIRACY, "Thunderbolts Conspiracy", "{3}{B}")
        .with_keywords(&[Flash])
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::permanent().subtype("Villain").you_control()),
                vec![],
                Effect::seq(vec![
                    // Rule 611.2e: it's a Hero as it enters.
                    Effect::EntersWith {
                        what: Objects::Triggering,
                        changes: CharacteristicChanges {
                            add_subtypes: strings(&["Hero"]),
                            ..Default::default()
                        },
                    },
                    Effect::PutOntoBattlefield {
                        what: Objects::Triggering,
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![(CounterKind::finality(), Amount::Fixed(1))],
                    },
                ]),
            )
            .with_text("Whenever a Villain you control dies, return it to the battlefield under its owner's control with a finality counter on it. That creature is a Hero in addition to its other types."),
        )
}
