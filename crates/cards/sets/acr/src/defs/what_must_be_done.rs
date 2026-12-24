use crate::helpers::*;
use crate::ids::WHAT_MUST_BE_DONE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// What Must Be Done: Choose one —
// • Let the World Burn — Destroy all artifacts and creatures.
// • Release Juno — Return target historic permanent card from your graveyard to the battlefield. It enters with two additional +1/+1 counters on it if it's a creature. (Artifacts, legendaries, and Sagas are historic.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WHAT_MUST_BE_DONE, "What Must Be Done", "{3}{W}{W}").modal(vec![
        (
            vec![],
            Effect::Destroy(Objects::Matching(artifact_or_creature())),
        ),
        (
            vec![TargetSpec::object(
                permanent_card(FilterZone::Graveyard).you_own().historic(),
            )],
            Effect::seq(vec![
                // Rule 614.12: a creature as it enters, not as a card.
                Effect::EntersWithCounters {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature(),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(2),
                },
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
            ]),
        ),
    ])
}
