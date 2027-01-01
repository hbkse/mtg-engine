//! What attacks and blocks are required or not allowed (rules 508.1, 509.1).

use super::{ContinuousEffectKind, Duration, GameState};
use crate::ability::{Restriction, StaticAbility, Who};
use crate::engine::asker::Asker;
use crate::engine::targets;
use crate::ids::{ObjectId, PlayerId};

impl GameState {
    /// Every restriction and requirement that applies to the permanent
    /// (rules 508.1c-d, 509.1b-c, 502.3, 701.26b), each with the player and
    /// object its filters are judged for ("you", "this"): from static
    /// abilities (`StaticAbility::Restriction`) and from resolved effects
    /// (`Effect::rule_about`). Rule 613.11: such effects on
    /// game rules apply after every other continuous effect: the filters see
    /// the permanent's final characteristics.
    pub(crate) fn restrictions_of(
        &self,
        id: ObjectId,
    ) -> Vec<(Restriction, PlayerId, Option<ObjectId>)> {
        let _layers = self.layer_session();
        let mut out = vec![];
        for src in self.static_sources() {
            for a in self.active_statics(src).iter() {
                if let StaticAbility::Restriction {
                    filter,
                    restriction,
                } = a
                    && targets::object_matches(
                        self,
                        filter,
                        id,
                        Asker::new(src.controller, Some(src.id)),
                    )
                {
                    out.push((restriction.clone(), src.controller, Some(src.id)));
                }
            }
        }
        out
    }

    /// Whether a restriction matching `pred` applies to the permanent (see
    /// `restrictions_of`).
    pub(crate) fn restricted(&self, id: ObjectId, pred: impl Fn(&Restriction) -> bool) -> bool {
        self.restrictions_of(id).iter().any(|(r, _, _)| pred(r))
    }

    /// How many effects put such a requirement on `id`: each is a
    /// requirement of its own (rules 508.1d, 509.1c: the number of
    /// requirements obeyed counts).
    pub(crate) fn times_required(
        &self,
        id: ObjectId,
        pred: impl Fn(&Restriction) -> bool,
    ) -> usize {
        self.restrictions_of(id)
            .iter()
            .filter(|(r, _, _)| pred(r))
            .count()
    }

    /// Whether a "can't attack" or "can't attack or block" restriction
    /// applies (rule 508.1c).
    pub fn cant_attack(&self, id: ObjectId) -> bool {
        self.restricted(id, |r| {
            matches!(r, Restriction::CantAttackOrBlock | Restriction::CantAttack)
        })
    }

    /// Rule 508.1c: whether a "can't attack [you]" restriction forbids the
    /// creature to attack `defender`.
    pub fn cant_attack_player(&self, id: ObjectId, defender: PlayerId) -> bool {
        self.restrictions_of(id).iter().any(|(r, controller, _)| {
            matches!(r, Restriction::CantAttackPlayer { who, .. }
                if Self::who_ok(*who, defender, *controller))
        })
    }

    /// Rule 508.1d: the "attacks [a player] if able" requirements on the
    /// creature, each as a test of a defending player.
    pub fn attack_player_requirements(&self, id: ObjectId) -> Vec<(Who, PlayerId)> {
        self.restrictions_of(id)
            .into_iter()
            .filter_map(|(r, controller, _)| match r {
                Restriction::AttacksPlayerIfAble(who) => Some((who, controller)),
                _ => None,
            })
            .collect()
    }

    /// Rule 508.1c: the fewest "no more than N creatures can attack [this]
    /// each combat" restrictions allow, if any apply.
    pub fn max_attackers_each_combat(&self, id: ObjectId) -> Option<u32> {
        self.restrictions_of(id)
            .into_iter()
            .filter_map(|(r, _, _)| match r {
                Restriction::MaxAttackersEachCombat(n) => Some(n),
                _ => None,
            })
            .min()
    }

    /// Rule 509.1b: the fewest "can't be blocked by more than N creatures"
    /// restrictions allow, if any apply.
    pub fn max_blockers(&self, id: ObjectId) -> Option<u32> {
        self.restrictions_of(id)
            .into_iter()
            .filter_map(|(r, _, _)| match r {
                Restriction::MaxBlockers(n) => Some(n),
                _ => None,
            })
            .min()
    }

    /// Rule 509.1b: the most "can't be blocked except by N or more
    /// creatures" restrictions require, if any apply.
    pub fn min_blockers(&self, id: ObjectId) -> Option<u32> {
        self.restrictions_of(id)
            .into_iter()
            .filter_map(|(r, _, _)| match r {
                Restriction::MinBlockers(n) => Some(n),
                _ => None,
            })
            .max()
    }

    /// "Attacks each combat if able", or "attacks this turn if able" and it
    /// hasn't yet (508.1d).
    pub fn must_attack(&self, id: ObjectId) -> bool {
        self.restricted(id, |r| matches!(r, Restriction::AttacksEachCombatIfAble))
            || !self.attacks_owed_this_turn(id).is_empty()
    }

    /// Rule 508.1d: the "attacks [a player] this turn if able" requirements
    /// the creature hasn't met since they began, each with the players it
    /// asks for, if it does.
    pub(crate) fn attacks_owed_this_turn(&self, id: ObjectId) -> Vec<Option<(Who, PlayerId)>> {
        self.restrictions_of(id)
            .into_iter()
            .filter_map(|(r, controller, _)| match r {
                Restriction::AttacksThisTurnIfAble { whom, since } => {
                    Some((whom.map(|w| (w, controller)), since.unwrap_or(0)))
                }
                _ => None,
            })
            .filter(|(whom, since)| {
                !crate::engine::targets::attacked_since(self, id, *since, |p| {
                    whom.is_none_or(|(who, controller)| {
                        p.is_some_and(|p| Self::who_ok(who, p, controller))
                    })
                })
            })
            .map(|(whom, _)| whom)
            .collect()
    }

    /// Rule 509.1a as modified by "can block an additional creature each
    /// combat": how many attackers this creature may block.
    /// "Can block any number of creatures" lifts the limit.
    pub fn max_blocks(&self, id: ObjectId) -> usize {
        let restrictions = self.restrictions_of(id);
        if restrictions
            .iter()
            .any(|(r, _, _)| matches!(r, Restriction::BlockAnyNumber))
        {
            return usize::MAX;
        }
        1 + restrictions
            .into_iter()
            .map(|(r, controller, source)| match r {
                Restriction::BlockAdditional(k) => {
                    self.evaluate_amount(&k, controller, source).max(0) as usize
                }
                _ => 0,
            })
            .sum::<usize>()
    }

    /// Whether it must be blocked if able (rule 509.1c).
    pub fn must_be_blocked(&self, id: ObjectId) -> bool {
        !self.must_be_blocked_by(id).is_empty()
    }

    /// Rule 509.1c: the "must be blocked [by a filter creature] if able"
    /// requirements on the attacker, each as a test of a would-be blocker.
    pub fn must_be_blocked_by(
        &self,
        id: ObjectId,
    ) -> Vec<(crate::target::ObjectFilter, PlayerId, Option<ObjectId>)> {
        self.restrictions_of(id)
            .into_iter()
            .filter_map(|(r, controller, source)| match r {
                Restriction::MustBeBlockedByIfAble(f) => Some((f, controller, source)),
                _ => None,
            })
            .collect()
    }

    /// "Doesn't untap during its controller's untap step" (502.3: effects
    /// can keep permanents from untapping).
    ///
    /// Rule 611.2a: "during [a player's] next untap step" says nothing of
    /// another player's untap step, though that comes first.
    pub fn doesnt_untap(&self, id: ObjectId) -> bool {
        let ap = self.turn.active_player;
        let of_another = |holder: ObjectId| {
            self.continuous_effects.iter().any(|e| {
                e.kind == ContinuousEffectKind::PlayerAbilities { holder }
                    && matches!(
                        e.duration,
                        Duration::ThroughNextUntapStep(Some(p))
                            | Duration::ThroughNextUntapSteps { player: Some(p), .. }
                            if p != ap
                    )
            })
        };
        self.restrictions_of(id).iter().any(|(r, _, source)| {
            matches!(r, Restriction::DoesntUntap) && !source.is_some_and(of_another)
        })
    }

    /// "Can't become untapped" (rules 701.26b, 101.2).
    pub fn cant_become_untapped(&self, id: ObjectId) -> bool {
        self.restricted(id, |r| matches!(r, Restriction::CantBecomeUntapped))
    }

    /// "Can't phase out" (rules 702.26b, 101.2).
    pub fn cant_phase_out(&self, id: ObjectId) -> bool {
        self.restricted(id, |r| matches!(r, Restriction::CantPhaseOut))
    }

    /// Rules 301.5c / 701.3a: whether the Equipment `what` may be attached
    /// to `to` as far as its "can be attached only to [filter]" abilities
    /// say (`StaticAbility::AttachOnlyTo`).
    pub(crate) fn attach_only_to_allows(&self, what: ObjectId, to: ObjectId) -> bool {
        let Some(obj) = self.object(what) else {
            return true;
        };
        let _layers = self.layer_session();
        // Rule 301.5c: "can't be equipped".
        if self.restricted(to, |r| matches!(r, Restriction::CantBeEquipped)) {
            return false;
        }
        self.active_statics(obj).iter().all(|st| match st {
            StaticAbility::AttachOnlyTo(filter) => {
                targets::object_matches(self, filter, to, Asker::new(obj.controller, Some(what)))
            }
            _ => true,
        })
    }

    /// Rules 702.17b / 509.1b: `blocker` "can block [attackers] as though
    /// it had reach", and `attacker` is one of them.
    pub fn blocks_as_though_reach(&self, blocker: ObjectId, attacker: ObjectId) -> bool {
        let _layers = self.layer_session();
        self.restrictions_of(blocker)
            .iter()
            .any(|(r, controller, source)| {
                matches!(r, Restriction::BlockAsThoughReach(attackers)
                    if targets::object_matches(self, attackers, attacker, Asker::new(*controller, *source)))
            })
    }

    /// "Can't be blocked by [filter]" (509.1b) on the attacker, and "can't
    /// block [filter]" on the blocker: may `blocker` block `attacker`?
    pub fn cant_be_blocked_by(&self, attacker: ObjectId, blocker: ObjectId) -> bool {
        let _layers = self.layer_session();
        self.restrictions_of(attacker)
            .iter()
            .any(|(r, controller, source)| {
                matches!(r, Restriction::CantBeBlockedBy(blockers)
                    if targets::object_matches(self, blockers, blocker, Asker::new(*controller, *source)))
            })
            || self
                .restrictions_of(blocker)
                .iter()
                .any(|(r, controller, source)| {
                    matches!(r, Restriction::CantBlockCreatures(attackers)
                        if targets::object_matches(self, attackers, attacker, Asker::new(*controller, *source)))
                })
    }
}
