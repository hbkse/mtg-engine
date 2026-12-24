//! Assimilate (rule 701.72), a keyword action.
//!
//! - 701.72a: "To assimilate a permanent, gain control of it and put a
//!   +1/+1 counter on it. It becomes a Borg artifact creature."
//! - 701.72b: "To assimilate a permanent card that's in a zone other than
//!   the battlefield, put it onto the battlefield under your control with a
//!   +1/+1 counter on it. It's a Borg artifact creature."
//!
//! Built from existing effects: [`Effect::assimilate`] gains control
//! (indefinitely, 611.2a), puts the counter on and makes it a Borg artifact
//! creature with a characteristic-changing effect with no duration;
//! [`Effect::assimilate_card`] registers the same changes for the card's
//! entering (611.2e: it's a Borg artifact creature as it enters) and puts
//! it onto the battlefield under the effect's controller's control with
//! the counter (614.1c). "Borg" replaces its creature types (205.1a:
//! setting a creature type replaces the others, a changeling's every type
//! included; the release notes: it keeps its other card types and its
//! non-creature subtypes).

use crate::card::CardType;
use crate::effect::{Amount, CharacteristicChanges, Effect, Objects, PlayerRef};
use crate::object::CounterKind;
use crate::state::ContinuousEffectKind;

/// Rules 701.72a-b: "it's a Borg artifact creature" (and loses all other
/// creature types).
pub fn borg_artifact_creature() -> CharacteristicChanges {
    CharacteristicChanges {
        add_types: vec![CardType::Artifact, CardType::Creature],
        set_subtypes: Some(vec!["Borg".into()]),
        ..Default::default()
    }
}

impl Effect {
    /// "Assimilate [these permanents]" (rule 701.72a): gain control of
    /// each, put a +1/+1 counter on it; it becomes a Borg artifact creature.
    pub fn assimilate(what: Objects) -> Effect {
        Effect::seq(vec![
            Effect::GainControl {
                what: what.clone(),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
            Effect::PutCounters {
                on: what.clone(),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
            Effect::Continuous {
                what,
                kind: ContinuousEffectKind::Characteristics(borg_artifact_creature()),
                until_end_of_turn: false,
            },
        ])
    }

    /// "Assimilate [these permanent cards]" from a zone other than the
    /// battlefield (rule 701.72b): each is put onto the battlefield under
    /// your control with a +1/+1 counter on it, a Borg artifact creature
    /// as it enters (611.2e). The permanents are its result (`Objects::named`).
    pub fn assimilate_card(what: Objects) -> Effect {
        Effect::seq(vec![
            Effect::EntersWith {
                what: what.clone(),
                changes: borg_artifact_creature(),
            },
            Effect::PutOntoBattlefield {
                what,
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(1))],
            },
        ])
    }
}
