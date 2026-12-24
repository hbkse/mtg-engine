//! Ward (rule 702.21): a triggered ability ("whenever this becomes the
//! target of a spell or ability an opponent controls, counter it unless
//! that player pays [cost]"), built from `Trigger::targeted` and
//! `Effect::PayOrElse`, marked `TriggeredAbility::ward` so that "ward
//! abilities of [those permanents] don't trigger"
//! (`StaticAbility::WardDoesntTrigger`, [`ward_doesnt_trigger`]) can find
//! it.

use crate::ability::{Ability, StaticAbility, Trigger, Who};
use crate::effect::Effect;
use crate::engine::asker::Asker;
use crate::ids::ObjectId;
use crate::mana::ManaCost;
use crate::state::GameState;
use crate::target::ObjectFilter;

impl Ability {
    /// Ward (rule 702.21a): "Whenever this permanent becomes the target of a
    /// spell or ability an opponent controls, counter it unless that player
    /// pays [cost]": `mana` (e.g. "{2}", or "" for none) and `life`.
    pub fn ward(mana: &str, life: i32) -> Ability {
        let cost = if mana.is_empty() {
            ManaCost::default()
        } else {
            ManaCost::parse(mana).expect("bad ward cost")
        };
        // Printed as "Ward {2}", "Ward—Pay 2 life." or "Ward—{3}, Pay 3 life."
        let text = match (mana.is_empty(), life) {
            (false, 0) => format!("Ward {mana}"),
            (true, n) => format!("Ward—Pay {n} life."),
            (false, n) => format!("Ward—{mana}, Pay {n} life."),
        };
        Self::triggered(
            Trigger::targeted(ObjectFilter::attached_self(), Who::Opponent),
            vec![],
            Effect::PayOrElse {
                payer: crate::effect::PlayerRef::Triggering,
                cost: crate::effect::ResolutionCost::Mana { mana: cost, life },
                then: None,
                otherwise: Some(Box::new(Effect::counter(
                    crate::effect::Objects::Triggering,
                ))),
            },
        )
        .with_text(&text)
        .marked_ward()
    }

    /// Ward with a cost other than mana and life (rule 702.21a):
    /// "Ward—[cost]", e.g. "Ward—Sacrifice three permanents." with the
    /// cost as written after the dash.
    pub fn ward_with(cost: crate::effect::ResolutionCost, written: &str) -> Ability {
        Self::triggered(
            Trigger::targeted(ObjectFilter::attached_self(), Who::Opponent),
            vec![],
            Effect::PayOrElse {
                payer: crate::effect::PlayerRef::Triggering,
                cost,
                then: None,
                otherwise: Some(Box::new(Effect::counter(
                    crate::effect::Objects::Triggering,
                ))),
            },
        )
        .with_text(&format!("Ward—{written}"))
        .marked_ward()
    }

    /// Rule 702.21a: marks a triggered ability as a ward ability.
    fn marked_ward(mut self) -> Ability {
        if let Ability::Triggered(t) = &mut self {
            t.ward = true;
        }
        self
    }
}

/// Rules 702.21a / 101.1: whether a static ability says the ward abilities
/// of `id` don't trigger (`StaticAbility::WardDoesntTrigger`).
pub(crate) fn ward_doesnt_trigger(s: &GameState, id: ObjectId) -> bool {
    crate::engine::replacement::static_effects(s, None)
        .into_iter()
        .any(|(src, _, st)| match st {
            StaticAbility::WardDoesntTrigger { filter } => crate::engine::targets::object_matches(
                s,
                &filter,
                id,
                Asker::new(src.controller, Some(src.id)),
            ),
            _ => false,
        })
}
