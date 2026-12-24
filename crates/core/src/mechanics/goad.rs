//! Goad (rule 701.15): a designation a permanent has while an effect says
//! so (`Restriction::Goaded`), by the player who controls that effect
//! (701.15a-b). It isn't an ability, so losing all abilities doesn't end it,
//! nor a copiable value. The declaration of attackers reads who goaded each
//! creature (`GameState::goaders`, `engine::combat`), filters ask whether
//! something is goaded (`Predicate::Goaded`), and a permanent that left the
//! battlefield keeps how it was (`GameObject::goaded_as_it_left`).
//! `Effect::NoLongerGoaded` ends it early.

use crate::ability::{Ability, Restriction, StaticAbility};
use crate::effect::{Effect, Objects};
use crate::engine::asker::Asker;
use crate::engine::{targets, zones};
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::state::{ContinuousEffect, ContinuousEffectKind, GameState};

/// The name `Effect::goad` gives the permanents it goads: "each creature
/// goaded this way" is `Objects::named(GOADED)`.
pub const GOADED: &str = "goaded";

impl Effect {
    /// "Goad [these creatures]" (rule 701.15a): until your next turn,
    /// they're goaded.
    pub fn goad(what: Objects) -> Effect {
        Effect::goaded_for(what, |goaded| Effect::UntilYourNextTurn(Box::new(goaded)))
    }

    /// "[These creatures] are goaded [for that long]": as `Effect::goad`,
    /// with the duration `lasting` gives ("for the rest of the game" is
    /// `Effect::for_the_rest_of_the_game`). Only those there now (a
    /// designation is given to permanents, 701.15b).
    pub fn goaded_for(what: Objects, lasting: impl FnOnce(Effect) -> Effect) -> Effect {
        Effect::seq(vec![
            Effect::call(GOADED, what),
            lasting(Effect::restrict(
                Objects::named(GOADED),
                Restriction::Goaded,
            )),
        ])
    }
}

impl GameState {
    /// The players who goaded the permanent, each once (rules 701.15c-d);
    /// for one that left the battlefield, as it last existed (608.2h).
    pub fn goaders(&self, id: ObjectId) -> Vec<PlayerId> {
        if self.object(id).is_none_or(|o| !o.is_on_battlefield()) {
            return self
                .last_known
                .get(&id)
                .map(|o| o.goaded_as_it_left.clone())
                .unwrap_or_default();
        }
        // Only the effects that goad are looked at: another's filter may ask
        // whether something is goaded.
        if !self.could_have_static(|st| {
            matches!(
                st,
                StaticAbility::Restriction {
                    restriction: Restriction::Goaded,
                    ..
                }
            )
        }) {
            return vec![];
        }
        let _layers = self.layer_session();
        let mut by = vec![];
        for src in self.static_sources() {
            if by.contains(&src.controller) {
                continue;
            }
            let goads = self.active_statics(src).iter().any(|st| {
                matches!(st, StaticAbility::Restriction { filter, restriction: Restriction::Goaded }
                    if targets::object_matches(self, filter, id, Asker::new(src.controller, Some(src.id))))
            });
            if goads {
                by.push(src.controller);
            }
        }
        by.sort();
        by
    }
}

/// Rule 701.15b: the effects of resolved spells and abilities that goaded
/// `ids` no longer do; one with nothing left to goad ends.
pub(crate) fn end_goading(s: &mut GameState, ids: &[ObjectId]) {
    let goads = |s: &GameState, holder: ObjectId| {
        s.object(holder).is_some_and(|o| {
            o.card.abilities.iter().any(|a| {
                matches!(
                    a,
                    Ability::Static(StaticAbility::Restriction {
                        restriction: Restriction::Goaded,
                        ..
                    })
                )
            })
        })
    };
    let goaded: Vec<ObjectId> = ids
        .iter()
        .copied()
        .filter(|id| !s.goaders(*id).is_empty())
        .collect();
    let holders: Vec<ObjectId> = s
        .continuous_effects
        .iter()
        .filter_map(|e| match e.kind {
            ContinuousEffectKind::PlayerAbilities { holder } if goads(s, holder) => Some(holder),
            _ => None,
        })
        .collect();
    let of = |e: &ContinuousEffect| {
        matches!(e.kind, ContinuousEffectKind::PlayerAbilities { holder }
            if holders.contains(&holder))
    };
    for e in s.continuous_effects.iter_mut().filter(|e| of(e)) {
        e.affected.retain(|id| !ids.contains(id));
    }
    zones::end_effects_where(s, |e| of(e) && e.affected.is_empty());
    for id in goaded {
        if s.goaders(id).is_empty() {
            s.log(msg!("log-no-longer-goaded", card = s.name_arg(id)));
        }
    }
}
