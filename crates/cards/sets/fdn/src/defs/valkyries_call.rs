use crate::helpers::*;
use crate::ids::VALKYRIES_CALL;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Valkyrie's Call: Whenever a nontoken, non-Angel creature you control dies, return that card to the battlefield under its owner's control with a +1/+1 counter on it. It has flying and is an Angel in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(VALKYRIES_CALL, "Valkyrie's Call", "{3}{W}{W}").with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().token(false).not_subtype("Angel")),
            vec![],
            Effect::seq(vec![
                // Rule 611.2e: it has flying and is an Angel as it enters.
                Effect::EntersWith {
                    what: Objects::Triggering,
                    changes: CharacteristicChanges {
                        add_subtypes: strings(&["Angel"]),
                        add_abilities: vec![Ability::Keyword(Flying)],
                        ..Default::default()
                    },
                },
                Effect::PutOntoBattlefield {
                    what: Objects::Triggering,
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(1))],
                },
            ]),
        )
        .with_text("Whenever a nontoken, non-Angel creature you control dies, return that card to the battlefield under its owner's control with a +1/+1 counter on it. It has flying and is an Angel in addition to its other types."),
    )
}
