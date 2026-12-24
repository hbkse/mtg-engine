use crate::ids::RECOMMISSION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Recommission: Return target artifact or creature card with mana value 3 or less from your graveyard to the battlefield. If a creature enters this way, it enters with an additional +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RECOMMISSION, "Recommission", "{1}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .you_own()
                .any_type(&[CardType::Artifact, CardType::Creature])
                .max_mana_value(3),
        )],
        Effect::seq(vec![
            // Rules 614.1c / 614.12: judged as it would exist on the
            // battlefield (its ruling: a noncreature artifact made a
            // creature there gets the counter).
            Effect::EntersWithCounters {
                what: Objects::Target(0),
                filter: ObjectFilter::creature(),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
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
    )
}
