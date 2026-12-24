//! Earthbend (keyword action 701.66): animate a land, put counters on it and
//! return it when it dies or is exiled; a sequence of existing effects.
//! Rule 701.66b: "whenever you earthbend" triggers as the delayed triggered
//! ability is created (`Effect::Bent`, `GameEvent::Bent`).

use crate::ability::Keyword;
use crate::effect::{Amount, CharacteristicChanges, Effect, Objects};
use crate::event::Bending;
use crate::object::CounterKind;

impl Effect {
    /// Earthbend N on the land target at `target` (rule 701.66a): "Target
    /// land you control becomes a 0/0 land creature with haste in addition
    /// to its other types. Put N +1/+1 counters on it. When that land dies
    /// or is put into exile, return it to the battlefield tapped under your
    /// control." The type change has no duration, so it lasts while the
    /// land stays on the battlefield (611.2a).
    pub fn earthbend(target: usize, n: u32) -> Effect {
        Effect::earthbend_by(target, Amount::Fixed(n as i32))
    }

    /// Earthbend X, X computed as it resolves ("earthbend X, where X is the
    /// number of Forests you control", rule 608.2h): `earthbend` with that
    /// many +1/+1 counters.
    pub fn earthbend_by(target: usize, n: Amount) -> Effect {
        Effect::seq(vec![
            Effect::Continuous {
                what: Objects::Target(target),
                kind: crate::state::ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![crate::card::CardType::Creature],
                    add_abilities: vec![crate::ability::Ability::Keyword(Keyword::Haste)],
                    set_base_pt: Some((0, 0)),
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
            Effect::PutCounters {
                on: Objects::Target(target),
                counter: CounterKind::PlusOnePlusOne,
                count: n,
            },
            Effect::Delayed {
                at: crate::state::DelayedAt::LeavesBattlefield {
                    target: Objects::Target(target),
                    to_graveyard: true,
                    to_exile: true,
                    elsewhere: false,
                },
                effect: Box::new(Effect::PutOntoBattlefield {
                    what: Objects::Triggering,
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: true,
                    counters: vec![],
                }),
                targets: vec![],
                this_turn: false,
            },
            // Rule 701.66b: the player earthbent as the delayed triggered
            // ability was created.
            Effect::Bent(Bending::Earth),
        ])
    }
}
