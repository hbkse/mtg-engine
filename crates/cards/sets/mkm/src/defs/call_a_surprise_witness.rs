use crate::helpers::{creature_card_in_your_graveyard, named, strings};
use crate::ids::CALL_A_SURPRISE_WITNESS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Call a Surprise Witness: Return target creature card with mana value 3 or less from your graveyard to the battlefield. Put a flying counter on it. It's a Spirit in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CALL_A_SURPRISE_WITNESS, "Call a Surprise Witness", "{1}{W}").spell(
        vec![TargetSpec::object(
            creature_card_in_your_graveyard().max_mana_value(3),
        )],
        Effect::seq(vec![
            // Rule 611.2e: it's a Spirit as it enters.
            Effect::EntersWith {
                what: Objects::Target(0),
                changes: CharacteristicChanges {
                    add_subtypes: strings(&["Spirit"]),
                    ..Default::default()
                },
            },
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            }
            .named("entered"),
            // Rule 608.2c: the counter is put on once it's on the
            // battlefield, not as it enters.
            Effect::PutCounters {
                on: Objects::named("entered"),
                counter: named("flying"),
                count: Amount::Fixed(1),
            },
        ]),
    )
}
