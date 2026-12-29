//! Combat (rules 506-511). Dealing the damage itself is in `damage`.
//!
//! Rules implemented here:
//! - 506.1: the five combat steps, skipping blockers and damage with no
//!   attackers (508.8) and adding a first-strike damage step (510.4); see
//!   `turn::next_step`.
//! - 506.2: defending players are those attacked; 506.3: only creatures
//!   attack or block (302.5), and never battles (508.1a, 509.1a); only
//!   players, planeswalkers (306.6) and battles (310.5, `AttackTarget::
//!   Battle`, `mechanics::battle`) are attacked.
//! - 506.4a: "can't attack" and "can't block" are checked only as attackers
//!   and blockers are declared, so such an effect arriving later doesn't
//!   remove a creature from combat.
//! - 506.4b: tapping an attacker or blocker after it's declared doesn't take
//!   it out of combat; 506.4c: a creature whose planeswalker left combat
//!   stays attacking but deals no combat damage (510.1b).
//! - 508.1a-c, f: who may attack and what; 508.1g: optional costs to
//!   attack (enlist, `mechanics::check_optional_attack_costs`); 508.1k: chosen creatures become
//!   attacking creatures; 508.1m / 508.2a / 508.3a: "whenever this creature
//!   attacks" triggers exactly when it is declared; 508.2b: those triggers go
//!   on the stack before the active player gets priority; 508.2: then the
//!   active player gets priority; 508.3: of the attack trigger conditions,
//!   "whenever [a creature] attacks" (508.3a) and "whenever [a player]
//!   attacks" (508.3d) are implemented; 508.6: "attacked this turn" (raid)
//!   means declared as an attacker.
//! - 509.1a-b: who may block, including evasion restrictions (flying 702.9b,
//!   menace 702.111b, "can't be blocked"); 509.1g: chosen creatures become
//!   blocking creatures; 509.1h: an attacker stays blocked; 509.2: the
//!   active player then gets priority.
//! - 510.1a-d: damage assignment; the attacking player divides damage among
//!   several blockers, and a trampler's beyond lethal (702.19b), through
//!   `Decision::AssignCombatDamage`; 510.1e: an illegal assignment is
//!   rejected; 510.2 / 703.4m: dealt simultaneously; 510.3 / 510.3a: then
//!   priority; 510.4: first strike and double strike (702.7b, 702.4b).
//! - 511.3: everything leaves combat as the end of combat step ends.
use crate::ability::Keyword;
use crate::ability::{Cost, Restriction, StaticAbility};
use crate::action::GameAction;
use crate::action::{
    AttackDeclaration, BlockDeclaration, DamageAssignment, EnlistDeclaration, Payment,
};
use crate::card::CardType;
use crate::engine::ask::{Shown, ask};
use crate::engine::asker::Asker;
use crate::engine::costs::{CostFor, CostPayer};
use crate::engine::damage::{self, DamageTarget};
use crate::engine::priority::give_priority;
use crate::engine::targets;
use crate::engine::triggers;
use crate::engine::{casting, status, turn};
use crate::error::InvalidAction;
use crate::event::GameEvent;
use crate::i18n::{Arg, msg};
use crate::ids::{ObjectId, PlayerId};
use crate::mana::ManaCost;
use crate::object::AttackTarget;
use crate::state::{Decision, GameState};
use crate::target::Target;
use crate::turn::Step;

pub(crate) fn any_attackers(s: &GameState) -> bool {
    let _layers = s.layer_session();
    s.permanents().any(|o| o.is_attacking())
}

pub(crate) fn any_first_strikers(s: &GameState) -> bool {
    let _layers = s.layer_session();
    s.permanents().filter(|o| o.in_combat()).any(|o| {
        s.has_keyword(o.id, Keyword::FirstStrike) || s.has_keyword(o.id, Keyword::DoubleStrike)
    })
}

/// Rule 506.2: players being attacked (directly or via their planeswalkers),
/// in APNAP order.
pub(crate) fn defending_players(s: &GameState) -> Vec<PlayerId> {
    let _layers = s.layer_session();
    let attacked: Vec<PlayerId> = s
        .permanents()
        .filter_map(|o| o.attacking)
        .filter_map(|t| attack_target_controller(s, t))
        .collect();
    s.apnap_order()
        .into_iter()
        .filter(|p| attacked.contains(p))
        .collect()
}

/// The defending player of what a creature attacks (rules 506.2, 508.5):
/// the player, the planeswalker's controller, or (310.9d) the battle's
/// protector. Rule 506.4c: a creature attacking a planeswalker that has
/// left the battlefield is still attacking and may still be blocked by
/// that planeswalker's controller (as it last existed).
pub(crate) fn attack_target_controller(s: &GameState, target: AttackTarget) -> Option<PlayerId> {
    match target {
        AttackTarget::Player(p) => Some(p),
        AttackTarget::Planeswalker(id) => s.last_known_object(id).map(|o| o.controller),
        AttackTarget::Battle(id) => s.last_known_object(id).and_then(|o| o.protector),
        AttackTarget::Nothing { defending, .. } => Some(defending),
    }
}

/// Rules 508.1a-c: why a creature its controller has on the battlefield
/// can't attack (tapped, summoning sick per 302.6, defender 702.3b, or an
/// effect), or `None` if it can. The reason is the id of its message
/// (`i18n/en/errors.ftl`), which takes no values.
pub(crate) fn cant_attack_reason(s: &GameState, id: ObjectId) -> Option<&'static str> {
    if s.object(id).is_none_or(|o| o.tapped) {
        Some("errors-its-tapped")
    } else if s
        .characteristics_arc(id)
        .is_some_and(|c| c.has_type(CardType::Battle))
    {
        // Rule 508.1a: the chosen creatures can't also be battles.
        Some("errors-battle-cant-attack")
    } else if !status::can_tap_creature(s, id) && !attacks_as_though_haste(s, id, None) {
        Some("errors-summoning-sickness")
    } else if held_back_by_defender(s, id)
        && !s.object(id).is_some_and(|o| {
            s.opponents(o.controller)
                .into_iter()
                .any(|p| attacks_player_as_though_no_defender(s, id, p))
        })
    {
        Some("errors-has-defender")
    } else if s.cant_attack(id) {
        Some("errors-effect-cant-attack")
    } else if s.turn.attackers_this_combat.as_ref().is_some_and(|f| {
        !crate::engine::targets::object_matches(s, f, id, Asker::new(s.turn.active_player, None))
    }) {
        // Rule 508.1c: "only [creatures] can attack during that combat
        // phase".
        Some("errors-only-some-attack")
    } else {
        None
    }
}

/// Rule 508.1b: what `player`'s creatures could attack: an opponent, a
/// planeswalker an opponent controls, or (310.5, 310.9b) a battle an
/// opponent protects, their own Sieges included.
pub(crate) fn attack_targets(s: &GameState, player: PlayerId) -> Vec<AttackTarget> {
    let mut out: Vec<AttackTarget> = s
        .opponents(player)
        .into_iter()
        .map(AttackTarget::Player)
        .collect();
    out.extend(
        s.permanents()
            .filter(|o| {
                o.controller != player
                    && s.characteristics_arc(o.id)
                        .is_some_and(|c| c.has_type(CardType::Planeswalker))
            })
            .map(|o| AttackTarget::Planeswalker(o.id)),
    );
    out.extend(
        s.permanents()
            .filter(|o| crate::mechanics::battle::attackable_by(s, o.id, player))
            .map(|o| AttackTarget::Battle(o.id)),
    );
    out
}

/// Rule 508.1c: whether no restriction forbids `id` to attack `target`: "can't
/// attack [you]", "can't attack [these planeswalkers]", and "can't attack
/// unless defending player controls
/// [filter]" (the defending player is the planeswalker's controller when it
/// attacks a planeswalker, 506.2). Rule 302.6: nor may a creature that only
/// some attacks are allowed "as though it had haste" make another one.
pub(crate) fn attack_target_allowed(s: &GameState, id: ObjectId, target: AttackTarget) -> bool {
    if !status::can_tap_creature(s, id) && !attacks_as_though_haste(s, id, Some(target)) {
        return false;
    }
    if let AttackTarget::Player(p) = target
        && s.cant_attack_player(id, p)
    {
        return false;
    }
    let Some(defender) = attack_target_controller(s, target) else {
        return false;
    };
    let _layers = s.layer_session();
    // Rules 702.3b / 609.4: "can attack [players who ...] as though it didn't
    // have defender": nothing else.
    if held_back_by_defender(s, id)
        && !matches!(target, AttackTarget::Player(p) if attacks_player_as_though_no_defender(s, id, p))
    {
        return false;
    }
    s.restrictions_of(id)
        .iter()
        .all(|(r, controller, source)| match r {
            // "Can't attack unless defending player is poisoned" (122.1f),
            // "... controls an Island".
            Restriction::CantAttackUnlessDefendingPlayer(condition) => {
                crate::engine::resolve::condition_holds(s, condition, defender, *source, false)
            }
            // "Can't attack a player unless that player ...": not about a
            // planeswalker or battle.
            Restriction::CantAttackPlayerUnless(condition) => {
                !matches!(target, AttackTarget::Player(_))
                    || crate::engine::resolve::condition_holds(
                        s, condition, defender, *source, false,
                    )
            }
            // "May attack only the nearest opponent in the chosen direction
            // and planeswalkers controlled by that opponent": of two
            // players the opponent is the nearest either way, which leaves
            // the battles (310.5).
            Restriction::AttacksOnlyInChosenDirection => {
                !matches!(target, AttackTarget::Battle(_))
                    || source
                        .and_then(|id| s.object(id))
                        .is_none_or(|o| o.chosen_direction.is_none())
            }
            // "Can't attack [planeswalkers matching this]".
            Restriction::CantAttackPermanent(filter) => match target {
                AttackTarget::Planeswalker(attacked) | AttackTarget::Battle(attacked) => {
                    !targets::object_matches(s, filter, attacked, Asker::new(*controller, *source))
                }
                AttackTarget::Player(_) | AttackTarget::Nothing { .. } => true,
            },
            // "Can't attack you or planeswalkers you control".
            Restriction::CantAttackPlayer {
                who,
                or_planeswalkers: true,
            } => {
                !matches!(target, AttackTarget::Planeswalker(_))
                    || !GameState::who_ok(*who, defender, *controller)
            }
            Restriction::CantAttackBattles => !matches!(target, AttackTarget::Battle(_)),
            _ => true,
        })
}

/// Rules 506.5 / 508.1c: restrictions on the declaration of attackers as a
/// whole: "no more than N creatures can attack [this planeswalker] each
/// combat", "can't attack unless N other [creatures] attack" ("can't attack
/// alone"), "can only attack alone". The error names the creature and why.
fn check_attack_restrictions(
    s: &GameState,
    pairs: &[(ObjectId, AttackTarget)],
) -> Result<(), (ObjectId, crate::i18n::Message)> {
    let _layers = s.layer_session();
    let most: Vec<AttackLimit> = attack_limits(s);
    if let Some(limit) = most.iter().find(|l| l.exceeded_by(pairs)) {
        return Err((
            pairs.last().map_or(ObjectId(0), |(id, _)| *id),
            crate::i18n::msg!("errors-max-attackers", max = limit.n),
        ));
    }
    for (id, target) in pairs {
        if let AttackTarget::Planeswalker(pw) = target {
            let count = pairs.iter().filter(|(_, t)| t == target).count() as u32;
            if let Some(max) = s.max_attackers_each_combat(*pw)
                && count > max
            {
                return Err((
                    *id,
                    crate::i18n::msg!("errors-max-attackers-each-combat", max = max),
                ));
            }
        }
        for (r, controller, source) in s.restrictions_of(*id) {
            match r {
                Restriction::CantAttackUnlessOthersAttack { at_least, others } => {
                    let n = pairs
                        .iter()
                        .filter(|(o, _)| {
                            o != id
                                && targets::object_matches(
                                    s,
                                    &others,
                                    *o,
                                    Asker::new(controller, source),
                                )
                        })
                        .count() as u32;
                    if n < at_least {
                        return Err((
                            *id,
                            crate::i18n::msg!("errors-attack-unless-others", count = at_least),
                        ));
                    }
                }
                // Rule 506.5: it's the only creature declared as an attacker.
                Restriction::AttacksOnlyAlone if pairs.len() > 1 => {
                    return Err((*id, crate::i18n::msg!("errors-attack-alone")));
                }
                _ => {}
            }
        }
    }
    Ok(())
}

/// Rule 508.1c: "no more than N creatures can attack [these players] each
/// combat" (`StaticAbility::MaxAttackersEachCombat`); `None`: attack at all.
struct AttackLimit {
    n: u32,
    defending: Option<Vec<PlayerId>>,
}

impl AttackLimit {
    fn exceeded_by(&self, pairs: &[(ObjectId, AttackTarget)]) -> bool {
        let attacking = pairs
            .iter()
            .filter(|(_, t)| match &self.defending {
                None => true,
                Some(players) => {
                    matches!(t, AttackTarget::Player(p) if players.contains(p))
                }
            })
            .count();
        attacking > self.n as usize
    }
}

/// The limits on how many creatures can attack this combat.
fn attack_limits(s: &GameState) -> Vec<AttackLimit> {
    let mut out = vec![];
    each_static(s, |st, you, _| {
        if let StaticAbility::MaxAttackersEachCombat { n, defending } = st {
            out.push(AttackLimit {
                n: *n,
                defending: defending.map(|who| {
                    s.players
                        .iter()
                        .map(|p| p.id)
                        .filter(|p| GameState::who_ok(who, *p, you))
                        .collect()
                }),
            });
        }
    });
    out
}

/// Rule 509.1b: the fewest "no more than N creatures can block each
/// combat" abilities allow, if any apply.
fn max_blocking_creatures(s: &GameState) -> Option<u32> {
    let mut most: Option<u32> = None;
    each_static(s, |st, _, _| {
        if let StaticAbility::MaxBlockersEachCombat { n } = st {
            most = Some(most.map_or(*n, |m| m.min(*n)));
        }
    });
    most
}

/// How many different creatures block in `pairs` of (blocker, attacker).
fn blocking_creatures(pairs: &[(ObjectId, ObjectId)]) -> usize {
    let mut seen: Vec<ObjectId> = vec![];
    for (b, _) in pairs {
        if !seen.contains(b) {
            seen.push(*b);
        }
    }
    seen.len()
}

/// One requirement on the declaration of attackers (rule 508.1d).
enum AttackRequirement {
    /// "Attacks each combat if able".
    Attacks(ObjectId),
    /// "Attacks [a player / that planeswalker] if able": obeyed by attacking
    /// one of these.
    AttacksOneOf(ObjectId, Vec<AttackTarget>),
    /// "Must attack [these] with at least one creature if able": obeyed when
    /// any creature attacks one of these; the id is the requirement's source.
    AnyAttacksOneOf(ObjectId, Vec<AttackTarget>),
    /// "Attacks if able if [one of these] attacks": a requirement only when
    /// the declaration meets its condition, so obeyed when the creature
    /// attacks or none of these does.
    AttacksIfAnyOf(ObjectId, Vec<ObjectId>),
}

/// Rule 508.1d: whether a requirement to attack applies to the creature
/// `id` itself, in the declaration `pairs`: "attacks if able", goaded
/// (701.15b), "attacks [that player / planeswalker] if able" while there is
/// one to attack, "attacks if able if [a creature] attacks" when that one
/// does. Whether the player could have declined it (a cost to attack, a
/// conflict with others) doesn't matter.
fn required_to_attack(s: &GameState, id: ObjectId, pairs: &[(ObjectId, AttackTarget)]) -> bool {
    let _layers = s.layer_session();
    let Some(player) = s.object(id).map(|o| o.controller) else {
        return false;
    };
    !s.goaders(id).is_empty()
        || s.restrictions_of(id)
            .into_iter()
            .any(|(r, controller, source)| {
                let such = |f: &crate::target::ObjectFilter, o: ObjectId| {
                    targets::object_matches(s, f, o, Asker::new(controller, source))
                };
                match r {
                    Restriction::AttacksEachCombatIfAble => true,
                    Restriction::AttacksPlayerIfAble(who) => attack_targets(s, player).iter().any(
                        |t| matches!(t, AttackTarget::Player(p) if GameState::who_ok(who, *p, controller)),
                    ),
                    Restriction::AttacksPlaneswalkerIfAble(f) => attack_targets(s, player)
                        .iter()
                        .any(|t| matches!(t, AttackTarget::Planeswalker(pw) if such(&f, *pw))),
                    Restriction::AttacksIfAbleIfAnyAttacks(f) => {
                        pairs.iter().any(|(a, _)| such(&f, *a))
                    }
                    _ => false,
                }
            })
}

/// Rule 508.1d: the attack requirements on one player's creatures, and the
/// search for the most that any declaration obeying every restriction
/// could obey (paying no costs to attack).
struct AttackProblem {
    /// Each creature able to attack, with what it could attack without a
    /// cost and without breaking a restriction on that single attack.
    options: Vec<(ObjectId, Vec<AttackTarget>)>,
    requirements: Vec<AttackRequirement>,
    /// Limits on how many creatures attack: more attackers never obey one
    /// already broken, so the search stops there.
    limits: Vec<AttackLimit>,
}

impl AttackProblem {
    fn new(s: &GameState, player: PlayerId) -> Self {
        let _layers = s.layer_session();
        let mut options = vec![];
        let mut requirements = vec![];
        // Rule 508.1d: requirements on the declaration as a whole ("each
        // opponent must attack you or a planeswalker you control with at
        // least one creature").
        let all_targets = attack_targets(s, player);
        for src in s.static_sources() {
            for st in s.active_statics(src) {
                if let StaticAbility::AttackWithAtLeastOneIfAble {
                    players,
                    defenders,
                    planeswalkers,
                    battles,
                } = st
                    && GameState::who_ok(players, player, src.controller)
                {
                    let such: Vec<AttackTarget> = all_targets
                        .iter()
                        .copied()
                        .filter(|t| match t {
                            AttackTarget::Player(_) => true,
                            AttackTarget::Planeswalker(_) => planeswalkers,
                            AttackTarget::Battle(_) => battles,
                            AttackTarget::Nothing { .. } => false,
                        })
                        .filter(|t| {
                            attack_target_controller(s, *t)
                                .is_some_and(|p| GameState::who_ok(defenders, p, src.controller))
                        })
                        .collect();
                    if !such.is_empty() {
                        requirements.push(AttackRequirement::AnyAttacksOneOf(src.id, such));
                    }
                }
            }
        }
        let whole = !requirements.is_empty();
        let limits = attack_limits(s);
        for id in s.creatures_controlled_by(player) {
            if cant_attack_reason(s, id).is_some() {
                continue;
            }
            let free: Vec<AttackTarget> = attack_targets(s, player)
                .into_iter()
                .filter(|t| attack_target_allowed(s, id, *t) && cost_to_attack(s, id, *t).is_none())
                .collect();
            if free.is_empty() {
                continue;
            }
            let before = requirements.len();
            // Rule 508.1d: one requirement for each effect.
            for _ in 0..s.times_required(id, |r| matches!(r, Restriction::AttacksEachCombatIfAble))
            {
                requirements.push(AttackRequirement::Attacks(id));
            }
            let owed = s.attacks_owed_this_turn(id);
            requirements.extend(
                owed.iter()
                    .filter(|whom| whom.is_none())
                    .map(|_| AttackRequirement::Attacks(id)),
            );
            for (who, controller) in s
                .attack_player_requirements(id)
                .into_iter()
                .chain(owed.into_iter().flatten())
            {
                let such: Vec<AttackTarget> = free
                    .iter()
                    .copied()
                    .filter(|t| matches!(t, AttackTarget::Player(p) if GameState::who_ok(who, *p, controller)))
                    .collect();
                if !such.is_empty() {
                    requirements.push(AttackRequirement::AttacksOneOf(id, such));
                }
            }
            // Rules 701.15b-d: for each player who goaded it, it attacks if
            // able and attacks a player other than that one if able.
            for goader in s.goaders(id) {
                requirements.push(AttackRequirement::Attacks(id));
                let others: Vec<AttackTarget> = free
                    .iter()
                    .copied()
                    .filter(|t| matches!(t, AttackTarget::Player(p) if *p != goader))
                    .collect();
                if !others.is_empty() {
                    requirements.push(AttackRequirement::AttacksOneOf(id, others));
                }
            }
            for (r, controller, source) in s.restrictions_of(id) {
                // Rule 508.1d: "attacks if able if [a filter creature]
                // attacks".
                if let Restriction::AttacksIfAbleIfAnyAttacks(filter) = &r {
                    let triggers: Vec<ObjectId> = s
                        .creatures_controlled_by(player)
                        .into_iter()
                        .filter(|o| {
                            targets::object_matches(s, filter, *o, Asker::new(controller, source))
                        })
                        .collect();
                    if !triggers.is_empty() {
                        requirements.push(AttackRequirement::AttacksIfAnyOf(id, triggers));
                    }
                }
                if let Restriction::AttacksPlaneswalkerIfAble(filter) = r {
                    let such: Vec<AttackTarget> = free
                        .iter()
                        .copied()
                        .filter(|t| {
                            matches!(t, AttackTarget::Planeswalker(pw)
                            if targets::object_matches(s, &filter, *pw, Asker::new(controller, source)))
                        })
                        .collect();
                    if !such.is_empty() {
                        requirements.push(AttackRequirement::AttacksOneOf(id, such));
                    }
                }
            }
            // A creature no requirement is about matters to the others only
            // through restrictions on the whole declaration, which don't
            // depend on what it attacks unless that's a planeswalker or
            // only some players are limited in their attackers.
            let targets = if requirements.len() == before
                && !whole
                && limits.iter().all(|l| l.defending.is_none())
                && let Some(p) = free.iter().find(|t| matches!(t, AttackTarget::Player(_)))
            {
                vec![*p]
            } else {
                free
            };
            options.push((id, targets));
        }
        AttackProblem {
            options,
            requirements,
            limits,
        }
    }

    fn is_obeyed(r: &AttackRequirement, pairs: &[(ObjectId, AttackTarget)]) -> bool {
        match r {
            AttackRequirement::Attacks(id) => pairs.iter().any(|(a, _)| a == id),
            AttackRequirement::AttacksOneOf(id, such) => {
                pairs.iter().any(|(a, t)| a == id && such.contains(t))
            }
            AttackRequirement::AnyAttacksOneOf(_, such) => {
                pairs.iter().any(|(_, t)| such.contains(t))
            }
            AttackRequirement::AttacksIfAnyOf(id, triggers) => {
                pairs.iter().any(|(a, _)| a == id)
                    || !pairs.iter().any(|(a, _)| triggers.contains(a))
            }
        }
    }

    fn obeyed(&self, pairs: &[(ObjectId, AttackTarget)]) -> usize {
        self.requirements
            .iter()
            .filter(|r| Self::is_obeyed(r, pairs))
            .count()
    }

    /// A requirement the declaration disobeys, for the error message (the
    /// id of its message, which takes no values).
    fn first_disobeyed(
        &self,
        pairs: &[(ObjectId, AttackTarget)],
    ) -> Option<(ObjectId, &'static str)> {
        self.requirements
            .iter()
            .find(|r| !Self::is_obeyed(r, pairs))
            .map(|r| match r {
                AttackRequirement::Attacks(id) => (*id, "errors-attacks-if-able"),
                AttackRequirement::AttacksOneOf(id, _) => (*id, "errors-attacks-that-if-able"),
                AttackRequirement::AnyAttacksOneOf(id, _) => {
                    (*id, "errors-attack-with-at-least-one")
                }
                AttackRequirement::AttacksIfAnyOf(id, _) => {
                    (*id, "errors-attacks-if-others-attack")
                }
            })
    }

    /// The most requirements a declaration obeying every restriction can
    /// obey, or `None` if the search is too large to finish.
    fn max_obeyed(&self, s: &GameState) -> Option<usize> {
        let mut best = 0;
        let mut visited = 0;
        let mut pairs = vec![];
        self.search(s, 0, &mut pairs, &mut best, &mut visited)
            .then_some(best)
    }

    /// The most requirements a declaration of exactly `chosen`, obeying every
    /// restriction, can obey, whatever each attacks; `None` if there's no
    /// such declaration.
    fn max_obeyed_attacking_with(
        &self,
        s: &GameState,
        player: PlayerId,
        chosen: &[ObjectId],
    ) -> Option<usize> {
        let targets = attack_targets(s, player);
        let options: Vec<Vec<AttackTarget>> = chosen
            .iter()
            .map(|id| {
                let allowed = |t: &&AttackTarget| attack_target_allowed(s, *id, **t);
                targets.iter().filter(allowed).copied().collect()
            })
            .collect();
        let mut best = None;
        // Every way to give each a target, as the digits of a number.
        let mut digits = vec![0; chosen.len()];
        for _ in 0..BLOCK_SEARCH_LIMIT {
            let pairs: Option<Vec<(ObjectId, AttackTarget)>> = chosen
                .iter()
                .zip(options.iter().zip(&digits))
                .map(|(id, (targets, digit))| Some((*id, *targets.get(*digit)?)))
                .collect();
            let pairs = pairs?;
            if check_attack_restrictions(s, &pairs).is_ok() {
                best = best.max(Some(self.obeyed(&pairs)));
            }
            let next = (0..digits.len()).find(|i| digits[*i] + 1 < options[*i].len());
            let Some(next) = next.filter(|_| best != Some(self.requirements.len())) else {
                break;
            };
            digits[..next].fill(0);
            digits[next] += 1;
        }
        best
    }

    fn search(
        &self,
        s: &GameState,
        i: usize,
        pairs: &mut Vec<(ObjectId, AttackTarget)>,
        best: &mut usize,
        visited: &mut usize,
    ) -> bool {
        if *best == self.requirements.len() {
            return true;
        }
        if self.limits.iter().any(|l| l.exceeded_by(pairs)) {
            return true;
        }
        *visited += 1;
        if *visited > BLOCK_SEARCH_LIMIT {
            return false;
        }
        let Some((creature, targets)) = self.options.get(i) else {
            if check_attack_restrictions(s, pairs).is_ok() {
                *best = (*best).max(self.obeyed(pairs));
            }
            return true;
        };
        if !self.search(s, i + 1, pairs, best, visited) {
            return false;
        }
        for t in targets {
            pairs.push((*creature, *t));
            let ok = self.search(s, i + 1, pairs, best, visited);
            pairs.pop();
            if !ok {
                return false;
            }
        }
        true
    }
}

/// Rules 302.6 / 702.10b: "can attack as though it had haste", for an attack
/// on `target`, or on anything it could attack with `None` (an effect may
/// say so of some players and their planeswalkers alone).
fn attacks_as_though_haste(s: &GameState, id: ObjectId, target: Option<AttackTarget>) -> bool {
    let _layers = s.layer_session();
    let attackable = || match target {
        Some(target) => vec![target],
        None => s
            .object(id)
            .map_or(vec![], |o| attack_targets(s, o.controller)),
    };
    s.static_sources().any(|src| {
        s.active_statics(src).iter().any(|st| {
            let StaticAbility::AttackAsThoughHaste { filter, defending } = st else {
                return false;
            };
            targets::object_matches(s, filter, id, Asker::new(src.controller, Some(src.id)))
                && defending.is_none_or(|who| {
                    attackable().into_iter().any(|target| {
                        // Rule 310.5: a battle is neither.
                        matches!(
                            target,
                            AttackTarget::Player(_) | AttackTarget::Planeswalker(_)
                        ) && attack_target_controller(s, target)
                            .is_some_and(|p| GameState::who_ok(who, p, src.controller))
                    })
                })
        })
    })
}

/// Rules 609.4 / 702.3b: "can attack as though it didn't have defender".
fn attacks_as_though_no_defender(s: &GameState, id: ObjectId) -> bool {
    let _layers = s.layer_session();
    s.static_sources().any(|src| {
        s.active_statics(src).iter().any(|st| {
            matches!(st, StaticAbility::AttackAsThoughNoDefender { filter }
                if targets::object_matches(s, filter, id, Asker::new(src.controller, Some(src.id))))
        })
    })
}

/// Rule 702.3b: whether `id` has defender, with no effect letting it attack
/// anything as though it didn't.
fn held_back_by_defender(s: &GameState, id: ObjectId) -> bool {
    s.has_keyword(id, Keyword::Defender) && !attacks_as_though_no_defender(s, id)
}

/// Rules 609.4 / 702.3b: whether `id` "can attack [players who ...] as though
/// it didn't have defender", `player` being one of them.
fn attacks_player_as_though_no_defender(s: &GameState, id: ObjectId, player: PlayerId) -> bool {
    let _layers = s.layer_session();
    s.static_sources().any(|src| {
        s.active_statics(src).iter().any(|st| {
            matches!(st, StaticAbility::AttackPlayersAsThoughNoDefender { filter, players }
            if targets::object_matches(s, filter, id, Asker::new(src.controller, Some(src.id)))
                && crate::engine::resolve::condition_holds(
                    s, players, player, Some(src.id), false,
                ))
        })
    })
}

/// Rules 509.1a / 609.4: "can block as though it were untapped".
fn blocks_as_though_untapped(s: &GameState, id: ObjectId) -> bool {
    let _layers = s.layer_session();
    s.static_sources().any(|src| {
        s.active_statics(src).iter().any(|st| {
            matches!(st, StaticAbility::BlockAsThoughUntapped { filter }
                if targets::object_matches(s, filter, id, Asker::new(src.controller, Some(src.id))))
        })
    })
}

/// "It assigns no combat damage this turn" (an exception to rule 510.1a).
fn assigns_no_combat_damage(s: &GameState, id: ObjectId) -> bool {
    s.restricted(id, |r| matches!(r, Restriction::AssignsNoCombatDamage))
}

/// "You may have this creature assign its combat damage as though it
/// weren't blocked" (an exception to rule 510.1c).
/// Whether `id` may assign its combat damage as though it weren't blocked
/// (an exception to rule 510.1c): `Some(true)` when an effect already chose
/// that it does, `Some(false)` when its controller chooses.
fn as_though_unblocked(s: &GameState, id: ObjectId) -> Option<bool> {
    let _layers = s.layer_session();
    let mut out = None;
    let mut found = |st: &StaticAbility, player: PlayerId, source: Option<ObjectId>| {
        if let StaticAbility::AssignCombatDamageAsThoughUnblocked { filter, forced } = st
            && targets::object_matches(s, filter, id, Asker::new(player, source))
        {
            out = Some(out.unwrap_or(false) || *forced);
        }
    };
    for src in s.static_sources() {
        for st in s.active_statics(src) {
            found(&st, src.controller, Some(src.id));
        }
    }
    out
}

/// Whether `id`'s controller may divide its combat damage among the
/// defending player and creatures they control (an exception to rules
/// 510.1b-c).
fn may_divide_among_defenders(s: &GameState, id: ObjectId) -> bool {
    let _layers = s.layer_session();
    s.static_sources().any(|src| {
        s.active_statics(src).iter().any(|st| {
            matches!(st, StaticAbility::DivideCombatDamageAmongDefenders { filter }
                if targets::object_matches(s, filter, id, Asker::new(src.controller, Some(src.id))))
        })
    })
}

/// Whether `id`'s controller may, when it's unblocked, have it assign its
/// combat damage to a creature the defending player controls (an exception to
/// rule 510.1b).
fn may_damage_a_creature_instead(s: &GameState, id: ObjectId) -> bool {
    let _layers = s.layer_session();
    s.static_sources().any(|src| {
        s.active_statics(src).iter().any(|st| {
            matches!(st, StaticAbility::AssignUnblockedDamageToACreature { filter }
                if targets::object_matches(s, filter, id, Asker::new(src.controller, Some(src.id))))
        })
    })
}

/// Rule 510.1: who assigns `id`'s combat damage: its controller, unless the
/// player it's attacking assigns it rather than them
/// (`StaticAbility::AssignCombatDamageOfYourAttackers`).
fn damage_assigner(s: &GameState, id: ObjectId) -> PlayerId {
    let obj = s.object(id).expect("a creature in combat");
    let Some(AttackTarget::Player(attacked)) = obj.attacking else {
        return obj.controller;
    };
    let _layers = s.layer_session();
    if s.static_sources()
        .filter(|src| src.controller == attacked)
        .any(|src| {
            s.active_statics(src)
                .iter()
                .any(|st| matches!(st, StaticAbility::AssignCombatDamageOfYourAttackers))
        })
    {
        attacked
    } else {
        obj.controller
    }
}

/// Rule 510.1a: a creature assigns combat damage equal to its power, or
/// its toughness if an effect says it assigns damage by toughness.
fn combat_damage_amount(s: &GameState, id: ObjectId) -> i32 {
    let _layers = s.layer_session();
    let by_toughness = s.static_sources().any(|src| {
        s.active_statics(src).iter().any(|st| {
            matches!(st, StaticAbility::AssignCombatDamageByToughness { filter }
                if targets::object_matches(s, filter, id, Asker::new(src.controller, Some(src.id))))
        })
    });
    if by_toughness {
        return s.toughness(id).unwrap_or(0);
    }
    let power = s.power(id).unwrap_or(0);
    // An exception to rule 510.1a: "if its power is negative, it assigns
    // combat damage as though its power were positive".
    let as_positive = s.ability_list(id).iter().any(|a| {
        matches!(
            a,
            crate::ability::Ability::Static(
                StaticAbility::AssignsCombatDamageAsThoughPowerPositive
            )
        )
    });
    if power < 0 && as_positive {
        -power
    } else {
        power
    }
}

/// Rule 508.1h: the cost to attack with `attacker` attacking `target`,
/// from "can't attack unless their controller pays" abilities, or `None`.
fn cost_to_attack(s: &GameState, attacker: ObjectId, target: AttackTarget) -> Option<CombatCost> {
    let _layers = s.layer_session();
    let defender = attack_target_controller(s, target)?;
    let mut total: Option<CombatCost> = None;
    let mut add = |st: &StaticAbility, controller: PlayerId, source: Option<ObjectId>| {
        if let StaticAbility::CostToAttack {
            attackers,
            defending,
            cost,
            planeswalkers,
            only_planeswalkers,
            other,
            x_is,
        } = st
            && match target {
                AttackTarget::Player(_) => !*only_planeswalkers,
                AttackTarget::Planeswalker(_) => *planeswalkers || *only_planeswalkers,
                // Rule 310.1: a battle is neither a player nor a
                // planeswalker: only "can't attack unless ..." covers it.
                AttackTarget::Battle(_) | AttackTarget::Nothing { .. } => {
                    *planeswalkers && *defending == crate::ability::Who::Any
                }
            }
            && GameState::who_ok(*defending, defender, controller)
            && targets::object_matches(s, attackers, attacker, Asker::new(controller, source))
        {
            total
                .get_or_insert_with(CombatCost::default)
                .add(s, cost, x_is, other, controller, source, attacker);
        }
    };
    for src in s.static_sources() {
        for st in s.active_statics(src) {
            add(&st, src.controller, Some(src.id));
        }
    }
    total
}

/// A cost to attack or block (rules 508.1h, 509.1d): its mana, and the
/// other costs ("sacrifice two Islands").
#[derive(Default)]
struct CombatCost {
    mana: ManaCost,
    other: Vec<Cost>,
}

impl CombatCost {
    /// Adds one ability's cost. Rule 107.3c: "{X} for each, where X is
    /// [amount]", that much generic mana, computed for its controller; "the
    /// number of counters on that creature" is about the one attacking or
    /// blocking, `declared` (`Objects::Affected`).
    #[allow(clippy::too_many_arguments)]
    fn add(
        &mut self,
        s: &GameState,
        cost: &ManaCost,
        x_is: &Option<crate::effect::Amount>,
        other: &[Cost],
        controller: PlayerId,
        source: Option<ObjectId>,
        declared: ObjectId,
    ) {
        let x = x_is.as_ref().map_or(0, |amount| {
            s.evaluate_amount_affecting(amount, controller, source, Some(declared))
                .max(0) as u32
        });
        self.mana
            .symbols
            .extend(cost.symbols.iter().map(|sym| match sym {
                crate::mana::ManaSymbol::X => crate::mana::ManaSymbol::Generic(x),
                other => *other,
            }));
        self.other.extend(other.iter().cloned());
    }
}

/// Rule 509.1d: each blocker's cost to block (`cost_to_block`), once
/// however many attackers it blocks.
fn block_costs(s: &GameState, blockers: &[BlockDeclaration]) -> Vec<(ObjectId, CombatCost)> {
    let mut costs: Vec<(ObjectId, CombatCost)> = vec![];
    for d in blockers {
        if !costs.iter().any(|(b, _)| *b == d.blocker) {
            let blocked: Vec<ObjectId> = blockers
                .iter()
                .filter(|x| x.blocker == d.blocker)
                .map(|x| x.attacker)
                .collect();
            if let Some(cost) = cost_to_block(s, d.blocker, &blocked) {
                costs.push((d.blocker, cost));
            }
        }
    }
    costs
}

/// Rules 508.1h / 509.1d: the costs other than mana to declare these
/// attackers or blockers, each with the creature it's for.
pub(crate) fn declaration_other_costs(
    s: &GameState,
    action: &crate::action::GameAction,
) -> Vec<(ObjectId, Vec<Cost>)> {
    use crate::action::GameAction;
    let (costs, declared): (Vec<(ObjectId, CombatCost)>, Vec<ObjectId>) = match action {
        GameAction::DeclareAttackers { attackers, .. } => (
            attackers
                .iter()
                .filter_map(|d| Some((d.attacker, cost_to_attack(s, d.attacker, d.target)?)))
                .collect(),
            attackers.iter().map(|d| d.attacker).collect(),
        ),
        GameAction::DeclareBlockers { blockers, .. } => (
            block_costs(s, blockers),
            blockers.iter().map(|d| d.blocker).collect(),
        ),
        _ => return vec![],
    };
    costs
        .into_iter()
        .map(|(id, mut cost)| {
            cost.other
                .iter_mut()
                .for_each(|c| c.bind_declared(&declared));
            (id, cost.other)
        })
        .filter(|(_, other)| !other.is_empty())
        .collect()
}

/// Rules 508.1h-j / 509.1d-f: pays the total cost to attack or block with
/// the declaration's payment: its non-mana costs (judged with the first
/// creature they're for as "this"), and its mana; any of it unpaid makes
/// the declaration illegal (`apply` then discards the state).
fn pay_combat_cost(
    s: &mut GameState,
    player: PlayerId,
    costs: Vec<(ObjectId, CombatCost)>,
    declared: &[ObjectId],
    payment: &Payment,
    what: &str,
) -> Result<(), InvalidAction> {
    let mut mana = ManaCost::default();
    let mut other: Vec<Cost> = vec![];
    let mut source = None;
    for (id, cost) in costs {
        mana.symbols.extend(cost.mana.symbols);
        if !cost.other.is_empty() {
            source.get_or_insert(id);
            other.extend(cost.other);
        }
    }
    for cost in &mut other {
        cost.bind_declared(declared);
    }
    if mana.symbols.is_empty() && other.is_empty() {
        if *payment != Payment::default() {
            return Err(InvalidAction::CannotPayCost {
                reason: crate::i18n::msg!("errors-no-combat-cost", action = what),
            });
        }
        return Ok(());
    }
    if payment.alternative.is_some() || (other.is_empty() && !payment.additional.is_empty()) {
        return Err(InvalidAction::CannotPayCost {
            reason: crate::i18n::msg!("errors-combat-cost-no-part", action = what),
        });
    }
    let payer = source.map(|source| CostPayer {
        player,
        source,
        payment,
        x: 0,
        kind: casting::AbilityPayKind::default(),
        paying: CostFor::Other,
        life_beside: 0,
        targets: &[],
    });
    if let Some(payer) = &payer {
        payer.check(s, &other)?;
    }
    // Rule 107.4f: the symbols the payment names are paid with 2 life
    // each.
    let mut life = 0;
    if !mana.symbols.is_empty() {
        let (rest, paid_life) =
            casting::phyrexian_payment(s, player, &mana, payment, CostFor::Other)?;
        mana = rest;
        life = paid_life;
    } else if payment.phyrexian_life > 0 {
        return Err(InvalidAction::CannotPayCost {
            reason: crate::i18n::msg!("errors-combat-cost-no-part", action = what),
        });
    }
    if !mana.symbols.is_empty() {
        casting::activate_mana_sources(s, player, payment)?;
        casting::pay_from_pool(
            s,
            player,
            &mana,
            0,
            casting::PaymentPurpose::Other,
            payment.pool.as_deref(),
        )?;
        s.log(msg!(
            "log-pays-to",
            player = s.player_arg(player),
            mana = mana.to_string(),
            action = what
        ));
    }
    if life > 0 {
        crate::engine::damage::pay_life(s, player, life);
    }
    if let Some(payer) = payer {
        // Rules 118.3 / 508.1i-j: what the mana abilities used can't pay
        // these.
        payer.pay(s, &other)?;
        s.log(msg!(
            "log-pays-cost-to",
            player = s.player_arg(player),
            action = what
        ));
    }
    Ok(())
}

/// Rules 508.1a-c: the creatures of `player` that aren't among the declared
/// attackers and could have been declared as one (on their own: that others
/// attacked didn't stop them).
fn could_attack_too(
    s: &GameState,
    player: PlayerId,
    declared: &[(ObjectId, AttackTarget)],
) -> Vec<ObjectId> {
    let _layers = s.layer_session();
    let targets = attack_targets(s, player);
    s.permanents()
        .filter(|o| o.controller == player && !declared.iter().any(|(id, _)| *id == o.id))
        .map(|o| o.id)
        .filter(|id| {
            s.characteristics_arc(*id).is_some_and(|c| c.is_creature())
                && cant_attack_reason(s, *id).is_none()
                && targets.iter().any(|t| {
                    attack_target_allowed(s, *id, *t)
                        && check_attack_restrictions(s, &[(*id, *t)]).is_ok()
                })
        })
        .collect()
}

/// Whether an effect says attacking doesn't cause `id` to tap (an exception
/// to rule 508.1f, `StaticAbility::AttackingDoesntTap`).
fn attacking_doesnt_tap(s: &GameState, player: PlayerId, id: ObjectId) -> bool {
    s.player_statics_with_sources(player, |st| {
        matches!(st, StaticAbility::AttackingDoesntTap { .. })
    })
    .iter()
    .any(|(st, controller, source)| {
        matches!(st, StaticAbility::AttackingDoesntTap { filter }
                if targets::object_matches(s, filter, id, Asker::new(*controller, *source)))
    })
}

/// Rules 508.1k / 509.1g: whether `id` is still a permanent `player`
/// controls once the costs to attack or block are paid.
fn still_controls(s: &GameState, player: PlayerId, id: ObjectId) -> bool {
    s.object(id)
        .is_some_and(|o| o.is_on_battlefield() && o.controller == player)
}

/// Rule 508.1h: whether every attack `id` could make has a cost.
fn attacks_only_for_a_cost(s: &GameState, id: ObjectId) -> bool {
    s.object(id).is_some_and(|o| {
        attack_targets(s, o.controller)
            .into_iter()
            .filter(|t| attack_target_allowed(s, id, *t))
            .all(|t| cost_to_attack(s, id, t).is_some())
    })
}

/// Rule 508.1a: the answer to `Decision::ChooseAttackers`: which of
/// `attacking`'s creatures attack. They must be able to attack together,
/// obeying as many requirements as any declaration (508.1c-d).
pub(crate) fn choose_attackers(
    s: &mut GameState,
    attacking: PlayerId,
    candidates: &[ObjectId],
    chosen: Vec<ObjectId>,
) -> Result<(), InvalidAction> {
    let distinct = (1..chosen.len()).all(|i| !chosen[..i].contains(&chosen[i]));
    let problem = AttackProblem::new(s, attacking);
    let legal = distinct
        && chosen.iter().all(|id| candidates.contains(id))
        && problem
            .max_obeyed_attacking_with(s, attacking, &chosen)
            .is_some_and(|n| problem.max_obeyed(s).is_none_or(|best| n >= best));
    if !legal {
        return Err(InvalidAction::InvalidChoice {
            reason: msg!("errors-cant-attack-together"),
        });
    }
    let none = chosen.is_empty();
    s.turn.attackers_chosen = Some(chosen);
    if none {
        return declare_attackers(s, attacking, vec![], &Payment::default(), &[], &[], &[]);
    }
    s.pending = Some(Decision::DeclareAttackers { player: attacking });
    Ok(())
}

pub(crate) fn declare_attackers(
    s: &mut GameState,
    player: PlayerId,
    attackers: Vec<AttackDeclaration>,
    payment: &Payment,
    enlist: &[EnlistDeclaration],
    exert: &[ObjectId],
    bands: &[Vec<ObjectId>],
) -> Result<(), InvalidAction> {
    let chosen = s.turn.attackers_chosen.clone();
    if let Some(chosen) = &chosen {
        // Rule 508.1h: a cost to attack is the active player's to pay or
        // refuse; the other player then chooses the attackers again.
        if attackers.is_empty() && chosen.iter().any(|id| attacks_only_for_a_cost(s, *id)) {
            s.log(msg!(
                "log-refuses-cost-to-attack",
                player = s.player_arg(player)
            ));
            s.turn.attackers_chosen = None;
            s.pending = Some(turn::attacker_decision(s, player));
            return Ok(());
        }
        let same = attackers.len() == chosen.len()
            && chosen
                .iter()
                .all(|id| attackers.iter().any(|d| d.attacker == *id));
        if !same {
            return Err(InvalidAction::InvalidChoice {
                reason: msg!("errors-attackers-as-chosen"),
            });
        }
    }
    for (i, decl) in attackers.iter().enumerate() {
        let id = decl.attacker;
        let obj = s.object(id).ok_or(InvalidAction::NoSuchObject(id))?;
        let illegal = |reason: &str| InvalidAction::IllegalAttacker {
            object: id,
            reason: crate::i18n::Message::new(reason, vec![]),
        };
        if attackers[..i].iter().any(|d| d.attacker == id) {
            return Err(illegal("errors-declared-twice"));
        }
        // Rule 508.1a: untapped creatures you've controlled continuously.
        if !obj.is_on_battlefield() || !s.characteristics_arc(id).is_some_and(|c| c.is_creature()) {
            return Err(illegal("errors-not-creature-on-battlefield"));
        }
        if obj.controller != player {
            return Err(illegal("errors-dont-control-it"));
        }
        if let Some(reason) = cant_attack_reason(s, id) {
            return Err(illegal(reason));
        }
        // Rule 508.1c: attack an opponent or a planeswalker an opponent controls.
        match decl.target {
            AttackTarget::Player(p) => {
                if p == player || !s.has_player(p) || !s.player(p).in_game() {
                    return Err(illegal("errors-attack-opponent-only"));
                }
                // Rule 508.1c: "can't attack [you]".
                if s.cant_attack_player(id, p) {
                    return Err(illegal("errors-effect-cant-attack-player"));
                }
            }
            AttackTarget::Planeswalker(pw) => {
                let ok = s.object(pw).is_some_and(|o| {
                    o.is_on_battlefield()
                        && s.characteristics_arc(pw)
                            .is_some_and(|c| c.has_type(CardType::Planeswalker))
                        && o.controller != player
                });
                if !ok {
                    return Err(illegal("errors-not-opponents-planeswalker"));
                }
            }
            // Rules 310.5 / 310.9b: a battle whose protector is a defending
            // player (an opponent), never by its protector.
            AttackTarget::Battle(b) => {
                if !crate::mechanics::battle::attackable_by(s, b, player) {
                    return Err(illegal("errors-not-opponents-battle"));
                }
            }
            AttackTarget::Nothing { .. } => {
                return Err(illegal("errors-attack-opponent-only"));
            }
        }
        // Rule 508.1c: "can't attack unless defending player controls ...".
        if !attack_target_allowed(s, id, decl.target) {
            return Err(illegal("errors-effect-cant-attack-that"));
        }
    }

    // Rule 508.1c: restrictions on the declaration as a whole.
    let pairs: Vec<(ObjectId, AttackTarget)> =
        attackers.iter().map(|d| (d.attacker, d.target)).collect();
    if let Err((object, reason)) = check_attack_restrictions(s, &pairs) {
        return Err(InvalidAction::IllegalAttacker { object, reason });
    }
    // Rule 508.1d: the declaration must obey as many requirements as any
    // declaration that disobeys no restriction. Attacking isn't required
    // when it would cost something: the player needn't pay (508.1d).
    let problem = AttackProblem::new(s, player);
    let obeyed = problem.obeyed(&pairs);
    if obeyed < problem.requirements.len()
        && let Some(best) = match &chosen {
            Some(chosen) => problem.max_obeyed_attacking_with(s, player, chosen),
            None => problem.max_obeyed(s),
        }
        && best > obeyed
    {
        let (object, reason) = problem
            .first_disobeyed(&pairs)
            .unwrap_or((ObjectId(0), "errors-a-requirement"));
        return Err(InvalidAction::IllegalAttacker {
            object,
            reason: crate::i18n::msg!(
                "errors-attack-requirements",
                requirement = crate::i18n::Message::new(reason, vec![]),
                obeyed = obeyed,
                best = best
            ),
        });
    }
    let stayed_back = could_attack_too(s, player, &pairs);
    // Judged as they're declared, before anything is tapped or paid.
    let had_to_attack: Vec<ObjectId> = attackers
        .iter()
        .map(|d| d.attacker)
        .filter(|id| required_to_attack(s, *id, &pairs))
        .collect();
    // Rule 508.1e: which creatures are banded with which.
    crate::mechanics::banding::check(s, &attackers, bands)?;
    // Rule 508.1g: the optional costs to attack chosen (enlist, 702.154b;
    // exert, 701.43d).
    crate::mechanics::check_optional_attack_costs(s, player, &attackers, enlist, exert)?;
    // Rule 508.1h: the total cost to attack, locked in now; 508.1i: mana
    // abilities named in the payment are activated; 508.1j: it is paid in
    // full or the declaration is illegal (the state is left untouched).
    let costs: Vec<(ObjectId, CombatCost)> = attackers
        .iter()
        .filter_map(|d| cost_to_attack(s, d.attacker, d.target).map(|c| (d.attacker, c)))
        .collect();
    let declared: Vec<ObjectId> = attackers.iter().map(|d| d.attacker).collect();
    // Rules 508.1f / 702.20b: attacking taps the creature unless it has
    // vigilance, before the costs are paid: it can't tap for them.
    for id in &declared {
        if !s.has_keyword(*id, Keyword::Vigilance) && !attacking_doesnt_tap(s, player, *id) {
            status::tap_attacking(s, *id);
        }
    }
    pay_combat_cost(s, player, costs, &declared, payment, "attack")?;
    let linked = crate::mechanics::pay_optional_attack_costs(s, player, enlist, exert)?;
    // Rule 508.1k: each chosen creature the active player still controls
    // (one may have been sacrificed for mana) becomes an attacking creature.
    let attackers: Vec<AttackDeclaration> = attackers
        .into_iter()
        .filter(|d| still_controls(s, player, d.attacker))
        .collect();
    for decl in &attackers {
        if let Some(attacker) = s.object_mut(decl.attacker) {
            attacker.attacking = Some(decl.target);
        }
    }
    s.turn.had_attackers |= !attackers.is_empty();
    s.pending = None;
    s.turn.attackers_chosen = None;
    if attackers.is_empty() {
        s.log(msg!(
            "log-attacks-with-nothing",
            player = s.player_arg(player)
        ));
    } else {
        let names: Vec<Arg> = attackers.iter().map(|d| s.name_arg(d.attacker)).collect();
        s.log(msg!(
            "log-attacks-with",
            player = s.player_arg(player),
            attackers = crate::engine::log::and_list(names)
        ));
    }
    for object in stayed_back {
        triggers::fire(s, GameEvent::DidntAttack { object });
    }
    crate::mechanics::banding::form(s, bands);
    // Rules 508.1m / 508.2a / 508.3a / 508.3d: "whenever this creature
    // attacks" and "whenever you attack" trigger now, and only now.
    if !attackers.is_empty() {
        let attacking: Vec<ObjectId> = attackers.iter().map(|d| d.attacker).collect();
        triggers::fire(
            s,
            GameEvent::Attacked {
                player,
                attackers: attacking,
                targets: attackers.iter().map(|d| d.target).collect(),
                // Rule 506.2.
                defenders: attackers
                    .iter()
                    .map(|d| attack_target_controller(s, d.target).unwrap_or(player))
                    .collect(),
                // Rules 508.1 / 603.10: each attacker as declared.
                as_declared: attackers
                    .iter()
                    .filter_map(|d| as_it_is(s, d.attacker))
                    .collect(),
                had_to_attack,
            },
        );
    }
    // Rules 607.2h / 508.2b: the abilities linked to the optional costs
    // paid (enlist's bonus, 702.154a) go on the stack with the attack
    // triggers, above them (603.3b: the order is their controller's).
    s.pending_triggers.extend(linked);
    // Rule 508.2: then the active player gets priority.
    give_priority(s, player);
    Ok(())
}

/// Rule 509.1d: the cost for `blocker` to block `blocked` (the attackers it
/// blocks), from "can't block [those creatures] unless their controller
/// pays" abilities, or `None`: once for the blocker, or, for an ability
/// about the attackers it blocks, once for each such attacker.
fn cost_to_block(s: &GameState, blocker: ObjectId, blocked: &[ObjectId]) -> Option<CombatCost> {
    let _layers = s.layer_session();
    let mut total: Option<CombatCost> = None;
    let mut add = |st: &StaticAbility, controller: PlayerId, source: Option<ObjectId>| {
        if let StaticAbility::CostToBlock {
            blockers,
            cost,
            attackers,
            other,
            x_is,
        } = st
            && targets::object_matches(s, blockers, blocker, Asker::new(controller, source))
        {
            let times = match attackers {
                None => 1,
                Some(f) => blocked
                    .iter()
                    .filter(|a| targets::object_matches(s, f, **a, Asker::new(controller, source)))
                    .count(),
            };
            for _ in 0..times {
                total
                    .get_or_insert_with(CombatCost::default)
                    .add(s, cost, x_is, other, controller, source, blocker);
            }
        }
    };
    for src in s.static_sources() {
        for st in s.active_statics(src) {
            add(&st, src.controller, Some(src.id));
        }
    }
    total
}

/// Calls `each` with every static ability that applies now, its controller
/// ("you") and its source: `GameState::static_sources`.
fn each_static(s: &GameState, mut each: impl FnMut(&StaticAbility, PlayerId, Option<ObjectId>)) {
    let _layers = s.layer_session();
    for src in s.static_sources() {
        for st in s.active_statics(src) {
            each(&st, src.controller, Some(src.id));
        }
    }
}

/// Rule 509.1: `player`'s blockers, declared by `declarer` (the player
/// themselves, or the one an effect has choose them). `proposed`: blocks
/// another player chose that have a cost to block, now `player`'s to pay
/// for (answering with exactly them) or refuse (with none) (rules
/// 509.1d-f).
pub(crate) fn declare_blockers(
    s: &mut GameState,
    player: PlayerId,
    declarer: PlayerId,
    proposed: &[BlockDeclaration],
    blockers: Vec<BlockDeclaration>,
    payment: &Payment,
) -> Result<(), InvalidAction> {
    if !proposed.is_empty() {
        // Refused: the other player chooses the blocks again.
        if blockers.is_empty() {
            s.log(msg!(
                "log-refuses-cost-to-block",
                player = s.player_arg(player)
            ));
            s.pending = Some(turn::blocker_decision(s, player));
            return Ok(());
        }
        let same = blockers.len() == proposed.len()
            && blockers.iter().all(|b| {
                proposed
                    .iter()
                    .any(|p| p.blocker == b.blocker && p.attacker == b.attacker)
            });
        if !same {
            return Err(InvalidAction::InvalidChoice {
                reason: msg!("errors-blocks-as-proposed"),
            });
        }
    }
    check_blocks(s, player, &blockers)?;

    // Rule 509.1d: the total cost to block, locked in now, once per
    // blocking creature; 509.1e: mana abilities named in the payment are
    // activated; 509.1f: it's paid in full or the declaration is illegal.
    let costs = block_costs(s, &blockers);
    // Rules 509.1d-f: the cost is the defending player's to pay or refuse,
    // so blocks another player chose that have one wait for their answer.
    if declarer != player && !costs.is_empty() {
        s.pending = Some(Decision::DeclareBlockers {
            player,
            defending: None,
            proposed: blockers,
        });
        return Ok(());
    }
    let declared: Vec<ObjectId> = blockers.iter().map(|d| d.blocker).collect();
    pay_combat_cost(s, player, costs, &declared, payment, "block")?;
    start_blocking(s, player, blockers);
    Ok(())
}

/// Rules 509.1a-c: whether `player`'s creatures may block as `blockers` says,
/// whatever it costs.
fn check_blocks(
    s: &GameState,
    player: PlayerId,
    blockers: &[BlockDeclaration],
) -> Result<(), InvalidAction> {
    let _layers = s.layer_session();
    for (i, decl) in blockers.iter().enumerate() {
        let id = decl.blocker;
        let illegal =
            |reason: crate::i18n::Message| InvalidAction::IllegalBlocker { object: id, reason };
        if blockers[..i]
            .iter()
            .any(|d| d.blocker == id && d.attacker == decl.attacker)
        {
            return Err(illegal(crate::i18n::msg!("errors-blocks-twice")));
        }
        // Rule 509.1a: one attacker per blocker, unless an effect lets it
        // block additional creatures.
        let count = blockers[..=i].iter().filter(|d| d.blocker == id).count();
        if count > s.max_blocks(id) {
            return Err(illegal(crate::i18n::msg!(
                "errors-max-blocks",
                max = s.max_blocks(id)
            )));
        }
        check_block(s, player, id, decl.attacker)?;
    }
    let pairs: Vec<(ObjectId, ObjectId)> =
        blockers.iter().map(|d| (d.blocker, d.attacker)).collect();
    check_block_restrictions(s, &pairs)?;
    // Rule 509.1c: the declaration must obey as many requirements as any
    // declaration that disobeys no restriction.
    let problem = BlockProblem::new(s, player);
    let obeyed = problem.obeyed(&pairs);
    if let Some(best) = problem.max_obeyed(s)
        && best > obeyed
    {
        let (object, reason) = problem
            .first_disobeyed(&pairs)
            .unwrap_or((ObjectId(0), "errors-a-requirement"));
        return Err(InvalidAction::IllegalBlocker {
            object,
            reason: crate::i18n::msg!(
                "errors-block-requirements",
                requirement = crate::i18n::Message::new(reason, vec![]),
                obeyed = obeyed,
                best = best
            ),
        });
    }
    Ok(())
}

/// The creatures attacking `defending`, a planeswalker they control or a
/// battle they protect.
pub(crate) fn attackers_of(s: &GameState, defending: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.attacking.and_then(|t| attack_target_controller(s, t)) == Some(defending))
        .map(|o| o.id)
        .collect()
}

/// Rule 700.3: `player` divided creatures into piles for the effect that has
/// them do it instead of declaring blockers (`StaticAbility::
/// BlockersInRandomPiles`): one spell or ability, however many combats this
/// turn it does so in.
fn record_piles(s: &mut GameState, player: PlayerId) {
    let source = {
        let _layers = s.layer_session();
        s.static_sources()
            .find(|src| {
                s.active_statics(src)
                    .contains(&StaticAbility::BlockersInRandomPiles)
            })
            .map(|src| src.id)
    };
    let recorded = |e: &crate::event::GameEvent| {
        matches!(e, crate::event::GameEvent::GuessedOrMadePiles { source: by, .. }
            if Some(*by) == source)
    };
    if let Some(source) = source
        && !s
            .history
            .this_turn
            .any(crate::event::EventKind::GuessedOrMadePiles, recorded)
    {
        triggers::fire(
            s,
            crate::event::GameEvent::GuessedOrMadePiles { player, source },
        );
    }
}

/// The answer to `Decision::DivideBlockers`: `player`'s creatures in piles,
/// each named by one of `attackers`, are assigned to them at random, and
/// each creature that can block its pile's attacker does (rule 509.1b; one
/// with a cost to block can't without paying it, 509.1d).
pub(crate) fn divide_blockers(
    s: &mut GameState,
    player: PlayerId,
    attackers: &[ObjectId],
    piles: Vec<BlockDeclaration>,
) -> Result<(), InvalidAction> {
    for (i, d) in piles.iter().enumerate() {
        let id = d.blocker;
        let illegal =
            |reason: crate::i18n::Message| InvalidAction::IllegalBlocker { object: id, reason };
        let theirs = s
            .object(id)
            .is_some_and(|o| o.is_on_battlefield() && o.controller == player && s.is_creature(id));
        if !theirs {
            return Err(illegal(msg!("errors-dont-control-it")));
        }
        if !attackers.contains(&d.attacker) {
            return Err(illegal(msg!("errors-not-attacking-you")));
        }
        let earlier = piles[..i].iter().filter(|e| e.blocker == id);
        if earlier.clone().any(|e| e.attacker == d.attacker) {
            return Err(illegal(msg!("errors-blocks-twice")));
        }
        let max = s.max_blocks(id);
        if earlier.count() >= max {
            return Err(illegal(msg!("errors-max-blocks", max = max)));
        }
    }
    record_piles(s, player);
    let mut assigned = attackers.to_vec();
    s.rng.shuffle(&mut assigned);
    let mut blockers = vec![];
    for (pile, attacker) in attackers.iter().zip(assigned) {
        let blocking: Vec<BlockDeclaration> = piles
            .iter()
            .filter(|d| d.attacker == *pile)
            .map(|d| BlockDeclaration {
                blocker: d.blocker,
                attacker,
            })
            .filter(|d| check_block(s, player, d.blocker, attacker).is_ok())
            .filter(|d| cost_to_block(s, d.blocker, &[attacker]).is_none())
            .collect();
        // Rule 509.1b: "can't be blocked except by two or more creatures".
        let pairs: Vec<(ObjectId, ObjectId)> =
            blocking.iter().map(|d| (d.blocker, attacker)).collect();
        if check_block_restrictions(s, &pairs).is_ok() {
            blockers.extend(blocking);
        }
    }
    start_blocking(s, player, blockers);
    Ok(())
}

/// Rule 509.1g: the declared `blockers` block, and the game goes on.
fn start_blocking(s: &mut GameState, player: PlayerId, blockers: Vec<BlockDeclaration>) {
    // Rule 509.1g: each chosen creature the defending player still controls
    // (one may have been sacrificed for mana) becomes a blocking creature;
    // 509.1h: the attacker becomes (and stays) blocked.
    let blockers: Vec<BlockDeclaration> = blockers
        .into_iter()
        .filter(|d| still_controls(s, player, d.blocker))
        .collect();
    for decl in &blockers {
        s.object_mut(decl.blocker)
            .unwrap()
            .blocking
            .push(decl.attacker);
        s.object_mut(decl.attacker).unwrap().blocked = true;
    }
    s.pending = None;
    // Rules 509.1i / 509.2a: abilities that trigger on blockers being
    // declared trigger now; they go on the stack before the active player
    // gets priority (509.2a, via `next_blocker_decision`).
    if !blockers.is_empty() {
        let mut newly_blocked: Vec<ObjectId> = vec![];
        for d in &blockers {
            if !newly_blocked.contains(&d.attacker) {
                newly_blocked.push(d.attacker);
            }
        }
        let mut blocks = blockers.iter().map(|d| (d.blocker, d.attacker)).collect();
        // Rule 702.22h: and the rest of each blocked attacker's band.
        crate::mechanics::banding::spread_blocks(s, &mut blocks, &mut newly_blocked);
        fire_blocks(s, blocks, true, newly_blocked);
    }
    if blockers.is_empty() {
        s.log(msg!("log-no-blockers", player = s.player_arg(player)));
    } else {
        let desc: Vec<Arg> = blockers
            .iter()
            .map(|d| {
                msg!(
                    "log-blocker",
                    blocker = s.name_arg(d.blocker),
                    attacker = s.name_arg(d.attacker)
                )
                .into()
            })
            .collect();
        s.log(msg!(
            "log-blocks",
            player = s.player_arg(player),
            blocks = crate::engine::log::and_list(desc)
        ));
    }
    turn::next_blocker_decision(s);
}

/// Rule 506.4: a permanent removed from combat stops being an attacking or
/// blocking creature; an attacker it blocked stays blocked (509.1h). A
/// creature that blocked it stays a blocking creature until it's removed
/// from combat itself or combat ends (509.1g; Fight to the Death's ruling):
/// the attacker stays in its `blocking`, as an attacker that left the
/// battlefield does, and it assigns combat damage only to the attackers in
/// it that are still attacking (510.1d, `AttackerDamage::of_blocker`).
/// Rule 506.4c: what attacks it stays an attacking creature, attacking
/// nothing.
pub(crate) fn remove_from_combat(s: &mut GameState, id: ObjectId) {
    stop_being_attacked(s, id);
    if let Some(obj) = s.object_mut(id) {
        obj.attacking = None;
        obj.blocking.clear();
        obj.blocked = false;
        // Rule 702.22f.
        obj.banded_with.clear();
    }
}

/// `Effect::ExchangeBlocks`: two blocking creatures exchange what they
/// block, or two attacking creatures what blocks them, if each of the new
/// blocks could be made (rule 509.1b).
pub(crate) fn exchange_blocks(s: &mut GameState, a: ObjectId, b: ObjectId) {
    let is = |id: ObjectId, f: fn(&crate::object::GameObject) -> bool| {
        s.object(id).is_some_and(|o| o.is_on_battlefield() && f(o))
    };
    if is(a, |o| o.is_blocking()) && is(b, |o| o.is_blocking()) {
        exchange_blocked(s, a, b);
    } else if is(a, |o| o.is_attacking()) && is(b, |o| o.is_attacking()) {
        exchange_blockers(s, a, b);
    }
}

/// Whether `blocker` could block `attacker` for its own controller (rule
/// 509.1b, `check_block`; costs apply only as blockers are declared): it, or
/// another creature in its band, which has it block them all (702.22h).
fn could_block(s: &GameState, blocker: ObjectId, attacker: ObjectId) -> bool {
    s.object(blocker).is_some_and(|o| {
        std::iter::once(attacker)
            .chain(crate::mechanics::banding::band_mates(s, attacker))
            .any(|a| check_block(s, o.controller, blocker, a).is_ok())
    })
}

/// Two blocking creatures (Sorrow's Path's rulings): each is removed from
/// combat, then blocks the attackers the other was blocking that are still
/// in combat; one with none left to block isn't a blocking creature any
/// more. The attackers never stop being blocked (509.1h).
fn exchange_blocked(s: &mut GameState, a: ObjectId, b: ObjectId) {
    let blocked_by = |id: ObjectId| -> Vec<ObjectId> {
        s.object(id).map_or(vec![], |o| {
            o.blocking
                .iter()
                .copied()
                .filter(|x| s.object(*x).is_some_and(|x| x.is_attacking()))
                .collect()
        })
    };
    let (by_a, by_b) = (blocked_by(a), blocked_by(b));
    // Rule 509.1a: and as many at once, a band being one block (702.22h).
    let could = |blocker: ObjectId, attackers: &[ObjectId]| {
        crate::mechanics::banding::blocked_together(s, attackers).len() <= s.max_blocks(blocker)
            && attackers.iter().all(|x| could_block(s, blocker, *x))
    };
    if !could(a, &by_b) || !could(b, &by_a) {
        return;
    }
    let mut blocks = vec![];
    for (blocker, attackers) in [(a, by_b), (b, by_a)] {
        remove_from_combat(s, blocker);
        for attacker in &attackers {
            blocks.push((blocker, *attacker));
            s.log(msg!(
                "log-effect-blocks",
                blocker = s.name_arg(blocker),
                attacker = s.name_arg(*attacker)
            ));
        }
        if let Some(o) = s.object_mut(blocker) {
            o.blocking = attackers;
        }
    }
    if !blocks.is_empty() {
        fire_blocks(s, blocks, true, vec![]);
    }
}

/// Rule 509.1i: `blocks` happened (`GameEvent::Blocks`), each creature
/// recorded as it was then.
pub(crate) fn fire_blocks(
    s: &mut GameState,
    blocks: Vec<(ObjectId, ObjectId)>,
    declared: bool,
    newly_blocked: Vec<ObjectId>,
) {
    let mut as_it_was: Vec<(ObjectId, crate::event::LastKnown)> = vec![];
    for id in blocks.iter().flat_map(|(b, a)| [*b, *a]) {
        if !as_it_was.iter().any(|(known, _)| *known == id)
            && let Some(was) = as_it_is(s, id)
        {
            as_it_was.push((id, was));
        }
    }
    triggers::fire(
        s,
        GameEvent::Blocks {
            blocks,
            declared,
            newly_blocked,
            as_it_was,
        },
    );
}

/// The record of a permanent as it is now, for looking back at an event
/// (rule 603.10).
fn as_it_is(s: &GameState, id: ObjectId) -> Option<crate::event::LastKnown> {
    let o = s.object(id)?;
    Some(
        crate::event::LastKnown::new(s.characteristics_arc(id)?, o.controller, o.card.is_token)
            .owned_by(o.owner),
    )
}

/// Two attacking creatures (General Jarkeld's rulings): each creature
/// blocking exactly one of them blocks the other instead. No ability
/// triggers: the creatures were already blocking and blocked.
fn exchange_blockers(s: &mut GameState, a: ObjectId, b: ObjectId) {
    let blockers = |of: ObjectId| -> Vec<ObjectId> {
        s.permanents()
            .filter(|o| o.blocking.contains(&of))
            .map(|o| o.id)
            .collect()
    };
    let (of_a, of_b) = (blockers(a), blockers(b));
    if !of_a.iter().all(|x| could_block(s, *x, b)) || !of_b.iter().all(|x| could_block(s, *x, a)) {
        return;
    }
    let only = |mine: &[ObjectId], other: &[ObjectId]| -> Vec<ObjectId> {
        mine.iter()
            .copied()
            .filter(|x| !other.contains(x))
            .collect()
    };
    let moves = [(only(&of_a, &of_b), a, b), (only(&of_b, &of_a), b, a)];
    for (blockers, from, to) in moves {
        for id in blockers {
            if let Some(o) = s.object_mut(id) {
                for x in o.blocking.iter_mut().filter(|x| **x == from) {
                    *x = to;
                }
            }
            s.log(msg!(
                "log-effect-blocks",
                blocker = s.name_arg(id),
                attacker = s.name_arg(to)
            ));
            // Rule 702.22h: with the rest of that attacker's band.
            crate::mechanics::banding::spread_blocks(s, &mut vec![(id, to)], &mut vec![]);
        }
    }
}

/// Rules 506.4 / 506.4c: `id` stops being attacked; its attackers go on
/// attacking nothing.
fn stop_being_attacked(s: &mut GameState, id: ObjectId) {
    let attackers: Vec<(ObjectId, AttackTarget)> = s
        .permanents()
        .filter_map(|a| {
            let target = a.attacking.filter(|t| {
                matches!(t, AttackTarget::Planeswalker(x) | AttackTarget::Battle(x) if *x == id)
            })?;
            let nothing = AttackTarget::Nothing {
                defending: attack_target_controller(s, target)?,
                was_planeswalker: matches!(target, AttackTarget::Planeswalker(_)),
            };
            Some((a.id, nothing))
        })
        .collect();
    for (attacker, nothing) in attackers {
        if let Some(a) = s.object_mut(attacker) {
            a.attacking = Some(nothing);
        }
    }
}

/// Rule 506.4: an attacking or blocking creature that stops being a
/// creature is removed from combat — except, 506.4d, a planeswalker that's
/// also being attacked: it stops being a blocking (or attacking) creature
/// but is still being attacked. (A planeswalker that stops being one stops
/// being attacked, `AttackerDamage::of`; if it's still a blocking creature
/// it goes on blocking.)
pub(crate) fn remove_noncreatures_from_combat(s: &mut GameState) {
    let gone: Vec<ObjectId> = {
        let _layers = s.layer_session();
        s.permanents()
            // Rule 506.4: or becomes a battle.
            .filter(|o| {
                o.in_combat()
                    && (!s.is_creature(o.id)
                        || s.characteristics_arc(o.id)
                            .is_some_and(|c| c.has_type(CardType::Battle)))
            })
            .map(|o| o.id)
            .collect()
    };
    for id in gone {
        let attacked = s
            .permanents()
            .any(|a| a.attacking == Some(AttackTarget::Planeswalker(id)));
        let planeswalker = s
            .characteristics_arc(id)
            .is_some_and(|c| c.has_type(CardType::Planeswalker));
        s.log(msg!(
            "log-stops-being-creature-in-combat",
            card = s.name_arg(id)
        ));
        if attacked && planeswalker {
            if let Some(o) = s.object_mut(id) {
                o.attacking = None;
                o.blocking.clear();
                o.banded_with.clear();
            }
        } else {
            remove_from_combat(s, id);
        }
    }
}

/// Restrictions on the declaration as a whole (rule 509.1b): menace needs
/// two or more blockers (702.111b); "can't be blocked by more than N
/// creatures" allows at most N, "except by N or more creatures" at least N;
/// "can't block alone" (506.5) needs another blocker.
fn check_block_restrictions(
    s: &GameState,
    pairs: &[(ObjectId, ObjectId)],
) -> Result<(), InvalidAction> {
    if let Some(max) = max_blocking_creatures(s)
        && blocking_creatures(pairs) > max as usize
    {
        return Err(InvalidAction::IllegalBlocker {
            object: pairs.last().map_or(ObjectId(0), |(b, _)| *b),
            reason: crate::i18n::msg!("errors-max-blocking-creatures", max = max),
        });
    }
    for (blocker, attacker) in pairs {
        // "Can't be blocked by more than N creatures".
        if let Some(max) = s.max_blockers(*attacker)
            && pairs.iter().filter(|(_, a)| a == attacker).count() > max as usize
        {
            return Err(InvalidAction::IllegalBlocker {
                object: *blocker,
                reason: crate::i18n::msg!("errors-max-blockers", max = max),
            });
        }
        if s.has_keyword(*attacker, Keyword::Menace)
            && pairs.iter().filter(|(_, a)| a == attacker).count() < 2
        {
            return Err(InvalidAction::IllegalBlocker {
                object: *blocker,
                reason: crate::i18n::msg!("errors-menace"),
            });
        }
        // "Can't be blocked except by N or more creatures".
        if let Some(min) = s.min_blockers(*attacker)
            && pairs.iter().filter(|(_, a)| a == attacker).count() < min as usize
        {
            return Err(InvalidAction::IllegalBlocker {
                object: *blocker,
                reason: crate::i18n::msg!("errors-min-blockers", min = min),
            });
        }
        // Rule 509.1b: "can't be blocked unless all creatures defending
        // player controls block it".
        if s.restricted(*attacker, |r| {
            matches!(r, Restriction::CantBeBlockedUnlessAllBlock)
        }) {
            let defender = s.object(*blocker).map(|o| o.controller);
            let all_block = s
                .permanents()
                .filter(|o| Some(o.controller) == defender && s.is_creature(o.id))
                .all(|o| pairs.contains(&(o.id, *attacker)));
            if !all_block {
                return Err(InvalidAction::IllegalBlocker {
                    object: *blocker,
                    reason: crate::i18n::msg!("errors-all-must-block"),
                });
            }
        }
        // Rule 506.5: "can't block unless N other [creatures] block" ("can't
        // block alone"): other creatures declared as blockers.
        for (r, controller, source) in s.restrictions_of(*blocker) {
            if let Restriction::CantBlockUnlessOthersBlock { at_least, others } = r {
                let mut other_blockers: Vec<ObjectId> = vec![];
                for (b, _) in pairs {
                    if b != blocker && !other_blockers.contains(b) {
                        other_blockers.push(*b);
                    }
                }
                let n = other_blockers
                    .iter()
                    .filter(|b| {
                        targets::object_matches(s, &others, **b, Asker::new(controller, source))
                    })
                    .count() as u32;
                if n < at_least {
                    return Err(InvalidAction::IllegalBlocker {
                        object: *blocker,
                        reason: crate::i18n::msg!("errors-block-unless-others", count = at_least),
                    });
                }
            }
        }
    }
    Ok(())
}

/// Rule 509.1c: the block requirements that apply to one defending
/// player's declaration, and the search for the most that any legal
/// declaration could obey.
struct BlockProblem {
    /// Each creature the player controls with the sets of attackers it may
    /// legally block (restrictions on single blocks already applied).
    options: Vec<(ObjectId, Vec<Vec<ObjectId>>)>,
    /// "All creatures able to block [attacker] do so", and "[creature]
    /// blocks [attacker] this turn if able": one requirement for each
    /// (creature, attacker) pair where the creature could block it, and
    /// for each effect that says so.
    lure: Vec<(ObjectId, ObjectId)>,
    /// "[Attacker] must be blocked [by a creature matching] if able": one
    /// requirement each, with the creatures that may obey it (`None`: any).
    must_be_blocked: Vec<(ObjectId, Vec<ObjectId>)>,
    /// "[Attacker] must be blocked by N or more creatures if able": one
    /// requirement each.
    must_be_blocked_by_many: Vec<(ObjectId, usize)>,
    /// "[Creature] blocks this turn if able": one requirement each, for
    /// creatures that could block.
    must_block: Vec<ObjectId>,
    /// The most creatures that can block (`max_blocking_creatures`): the
    /// search stops at a declaration with more.
    max_blocking: Option<u32>,
}

/// Declarations explored before the search gives up and accepts the
/// declaration as made (large boards; realistic ones stay far below).
const BLOCK_SEARCH_LIMIT: usize = 200_000;

impl BlockProblem {
    fn new(s: &GameState, player: PlayerId) -> Self {
        let attackers: Vec<ObjectId> = s
            .permanents()
            .filter(|o| o.attacking.and_then(|t| attack_target_controller(s, t)) == Some(player))
            .map(|o| o.id)
            .collect();
        let mut options = vec![];
        let mut lure = vec![];
        let mut must_block = vec![];
        for c in s.creatures_controlled_by(player) {
            // Rule 509.1c: a creature that would cost something to block
            // isn't required to.
            let able: Vec<ObjectId> = attackers
                .iter()
                .copied()
                .filter(|a| {
                    cost_to_block(s, c, &[*a]).is_none() && check_block(s, player, c, *a).is_ok()
                })
                .collect();
            // "Blocks [each such attacking creature] if able": one
            // requirement for each it could block. Each effect is a
            // requirement of its own (702.39b: two instances of provoke).
            let restrictions = s.restrictions_of(c);
            for a in &able {
                let told = restrictions
                    .iter()
                    .filter(|(r, you, source)| {
                        matches!(r, Restriction::BlocksEachIfAble(which)
                            if targets::object_matches(s, which, *a, Asker::new(*you, *source)))
                    })
                    .count();
                let all = s.times_required(*a, |r| matches!(r, Restriction::AllAbleToBlockDoSo));
                lure.extend(std::iter::repeat_n((c, *a), told + all));
            }
            if !able.is_empty() {
                let times = s.times_required(c, |r| matches!(r, Restriction::BlocksIfAble));
                must_block.extend(std::iter::repeat_n(c, times));
            }
            let mut sets = vec![vec![]];
            subsets_up_to(&able, s.max_blocks(c), &mut vec![], 0, &mut sets);
            options.push((c, sets));
        }
        // Rule 509.1c: "must be blocked [by a filter creature] if able":
        // only a matching creature obeys it.
        let mut must_be_blocked: Vec<(ObjectId, Vec<ObjectId>)> = vec![];
        for a in &attackers {
            for (filter, controller, source) in s.must_be_blocked_by(*a) {
                let by = s
                    .creatures_controlled_by(player)
                    .into_iter()
                    .filter(|c| {
                        crate::engine::targets::object_matches(
                            s,
                            &filter,
                            *c,
                            Asker::new(controller, source),
                        )
                    })
                    .collect();
                must_be_blocked.push((*a, by));
            }
        }
        // Rule 509.1c: "must be blocked by N or more creatures if able".
        let must_be_blocked_by_many = attackers
            .iter()
            .flat_map(|a| {
                s.restrictions_of(*a)
                    .into_iter()
                    .filter_map(|(r, _, _)| match r {
                        Restriction::MustBeBlockedByAtLeastIfAble(n) => Some((*a, n as usize)),
                        _ => None,
                    })
            })
            .collect();
        BlockProblem {
            options,
            lure,
            must_be_blocked,
            must_be_blocked_by_many,
            must_block,
            max_blocking: max_blocking_creatures(s),
        }
    }

    fn obeyed(&self, pairs: &[(ObjectId, ObjectId)]) -> usize {
        self.lure.iter().filter(|p| pairs.contains(p)).count()
            + self
                .must_be_blocked
                .iter()
                .filter(|r| Self::blocked_as_required(r, pairs))
                .count()
            + self
                .must_be_blocked_by_many
                .iter()
                .filter(|r| Self::blocked_by_enough(r, pairs))
                .count()
            + self
                .must_block
                .iter()
                .filter(|c| pairs.iter().any(|(b, _)| b == *c))
                .count()
    }

    /// Whether a "must be blocked [by ...]" requirement is obeyed: a
    /// creature that may obey it blocks the attacker.
    fn blocked_as_required(
        (attacker, by): &(ObjectId, Vec<ObjectId>),
        pairs: &[(ObjectId, ObjectId)],
    ) -> bool {
        pairs.iter().any(|(b, a)| a == attacker && by.contains(b))
    }

    /// Whether a "must be blocked by N or more creatures" requirement is
    /// obeyed: that many creatures block the attacker.
    fn blocked_by_enough(
        (attacker, n): &(ObjectId, usize),
        pairs: &[(ObjectId, ObjectId)],
    ) -> bool {
        pairs.iter().filter(|(_, a)| a == attacker).count() >= *n
    }

    /// A creature whose requirement the declaration disobeys, and the
    /// requirement (a message key), for the error message.
    fn first_disobeyed(&self, pairs: &[(ObjectId, ObjectId)]) -> Option<(ObjectId, &'static str)> {
        self.lure
            .iter()
            .find(|p| !pairs.contains(p))
            .map(|(c, _)| (*c, "errors-blocks-that-if-able"))
            .or_else(|| {
                self.must_be_blocked
                    .iter()
                    .find(|r| !Self::blocked_as_required(r, pairs))
                    .map(|(a, _)| (*a, "errors-blocked-if-able"))
            })
            .or_else(|| {
                self.must_be_blocked_by_many
                    .iter()
                    .find(|r| !Self::blocked_by_enough(r, pairs))
                    .map(|(a, _)| (*a, "errors-blocked-by-more-if-able"))
            })
            .or_else(|| {
                self.must_block
                    .iter()
                    .find(|c| !pairs.iter().any(|(b, _)| b == *c))
                    .map(|c| (*c, "errors-blocks-if-able"))
            })
    }

    /// The most requirements a declaration obeying every restriction can
    /// obey, or `None` when there are no requirements (or the search is too
    /// large to finish).
    fn max_obeyed(&self, s: &GameState) -> Option<usize> {
        let ceiling = self.lure.len()
            + self.must_be_blocked.len()
            + self.must_be_blocked_by_many.len()
            + self.must_block.len();
        if ceiling == 0 {
            return None;
        }
        let mut best = 0;
        let mut visited = 0;
        let mut pairs = vec![];
        let finished = self.search(s, 0, &mut pairs, &mut best, &mut visited, ceiling);
        finished.then_some(best)
    }

    /// Depth-first over each creature's options; returns false if it hit
    /// the limit.
    fn search(
        &self,
        s: &GameState,
        i: usize,
        pairs: &mut Vec<(ObjectId, ObjectId)>,
        best: &mut usize,
        visited: &mut usize,
        ceiling: usize,
    ) -> bool {
        if *best == ceiling {
            return true;
        }
        if self
            .max_blocking
            .is_some_and(|max| blocking_creatures(pairs) > max as usize)
        {
            return true;
        }
        *visited += 1;
        if *visited > BLOCK_SEARCH_LIMIT {
            return false;
        }
        let Some((creature, sets)) = self.options.get(i) else {
            if check_block_restrictions(s, pairs).is_ok() {
                *best = (*best).max(self.obeyed(pairs));
            }
            return true;
        };
        for set in sets {
            let before = pairs.len();
            pairs.extend(set.iter().map(|a| (*creature, *a)));
            let ok = self.search(s, i + 1, pairs, best, visited, ceiling);
            pairs.truncate(before);
            if !ok {
                return false;
            }
        }
        true
    }
}

/// Every non-empty subset of `items[from..]` with at most `max` elements,
/// added to `out` (extending `current`).
fn subsets_up_to(
    items: &[ObjectId],
    max: usize,
    current: &mut Vec<ObjectId>,
    from: usize,
    out: &mut Vec<Vec<ObjectId>>,
) {
    if current.len() == max {
        return;
    }
    for i in from..items.len() {
        current.push(items[i]);
        out.push(current.clone());
        subsets_up_to(items, max, current, i + 1, out);
        current.pop();
    }
}

/// Rule 511.3: remove everything from combat.
pub(crate) fn remove_all_from_combat(s: &mut GameState) {
    s.turn.first_strikers.clear();
    for obj in s.objects.values_mut() {
        obj.attacking = None;
        obj.blocking.clear();
        obj.blocked = false;
        obj.banded_with.clear();
    }
}

/// Where an attacking creature's combat damage can go this step.
struct AttackerDamage {
    amount: u32,
    blocked: bool,
    /// The creatures blocking it, each with the damage that's lethal to it.
    blockers: Vec<(ObjectId, u32)>,
    /// What it's attacking, unless that has left combat (506.4c, 510.1b).
    defender: Option<Target>,
    trample: bool,
    /// A blocked attacker that may assign its combat damage as though it
    /// weren't blocked: what it's attacking (an exception to 510.1c).
    unblocked_to: Option<Target>,
    /// An effect already chose that it assigns its damage as though it
    /// weren't blocked: that's the only assignment.
    forced_unblocked: bool,
    /// The defending player and the creatures they control, when its
    /// controller may divide its combat damage among those (an exception to
    /// 510.1b-c).
    divided_among: Vec<Target>,
    /// Then all of it to one of them, not divided
    /// (`StaticAbility::AssignUnblockedDamageToACreature`).
    undivided: bool,
    /// Trample over planeswalkers (rule 702.19c), attacking a planeswalker:
    /// the damage that must be assigned to it before the rest may go to
    /// this player, its controller.
    over_planeswalker: Option<(u32, Target)>,
}

impl AttackerDamage {
    /// Rule 302.4a: a creature deals combat damage equal to its power;
    /// 510.1a: with 0 or less power it assigns none, nor does one that
    /// "assigns no combat damage this turn".
    fn of(s: &GameState, attacker: ObjectId) -> Option<Self> {
        Self::of_counting(s, attacker, true)
    }

    /// `of`; with `others`, lethal damage counts what the other attacking
    /// creatures assign to the same blockers in this step (rule 702.19b),
    /// known once chosen or when there is only one way to assign it.
    fn of_counting(s: &GameState, attacker: ObjectId, others: bool) -> Option<Self> {
        let _layers = s.layer_session();
        let power = combat_damage_amount(s, attacker);
        if power <= 0 || assigns_no_combat_damage(s, attacker) {
            return None;
        }
        let obj = s.object(attacker)?;
        if !obj.is_attacking() {
            return Self::of_blocker(s, attacker, power as u32);
        }
        let defender = match obj.attacking? {
            AttackTarget::Player(p) => Some(Target::Player(p)),
            // Rule 506.4: one that stopped being a planeswalker is no
            // longer being attacked.
            AttackTarget::Planeswalker(pw) => s
                .object(pw)
                .filter(|o| o.is_on_battlefield())
                .filter(|_| {
                    s.characteristics_arc(pw)
                        .is_some_and(|c| c.has_type(CardType::Planeswalker))
                })
                .map(|_| Target::Object(pw)),
            // Rules 506.4 / 310.9b: one that stopped being a battle, left,
            // or whose control changed so that the attacker's controller
            // can no longer attack it, is no longer being attacked.
            AttackTarget::Battle(b) => {
                crate::mechanics::battle::attackable_by(s, b, obj.controller)
                    .then_some(Target::Object(b))
            }
            AttackTarget::Nothing { .. } => None,
        };
        // Rule 702.19c: a variant of trample.
        let over = s.has_keyword(attacker, Keyword::TrampleOverPlaneswalkers);
        // Rule 702.19e: the planeswalker it attacked was removed from combat,
        // so its damage may be assigned to the defending player. Rule
        // 702.19f: never without trample over planeswalkers.
        let was_planeswalker = matches!(
            obj.attacking,
            Some(
                AttackTarget::Planeswalker(_)
                    | AttackTarget::Nothing {
                        was_planeswalker: true,
                        ..
                    }
            )
        );
        let defender = defender.or_else(|| {
            let player = attack_target_controller(s, obj.attacking?)?;
            (over && was_planeswalker).then_some(Target::Player(player))
        });
        let deathtouch = s.has_keyword(attacker, Keyword::Deathtouch);
        // Worked out for the first that asks.
        let by_others = std::cell::OnceCell::new();
        let assign_others = || -> Vec<DamageAssignment> {
            if !others {
                return vec![];
            }
            attackers(s)
                .into_iter()
                .filter(|a| *a != attacker && deals_damage_now(s, *a))
                // Not known yet: still to be chosen.
                .filter(|a| !s.turn.damage_assignment_pending.contains(a))
                .filter_map(|a| {
                    let chosen = s
                        .turn
                        .damage_assigned
                        .iter()
                        .find(|(x, _)| *x == a)
                        .map(|(_, v)| v.clone());
                    chosen.or_else(|| {
                        Self::of_counting(s, a, false)
                            .filter(|d| !d.has_choice())
                            .map(|d| d.forced())
                    })
                })
                .flatten()
                .collect()
        };
        let assigned_by_others = |to: ObjectId| -> i32 {
            let assigned = by_others.get_or_init(assign_others).iter();
            assigned
                .filter(|d| d.target == Target::Object(to))
                .map(|d| d.amount as i32)
                .sum()
        };
        let blockers = s
            .permanents()
            .filter(|o| o.blocking.contains(&attacker))
            .map(|o| {
                // Rule 702.19b: lethal damage takes into account damage
                // already marked and damage other creatures are assigning
                // in this step; 702.2c: with deathtouch any nonzero amount
                // is lethal.
                let marked = o.damage + assigned_by_others(o.id);
                let left = crate::engine::damage::lethal_damage_left(s, o.id, marked) as u32;
                (o.id, if deathtouch { left.min(1) } else { left })
            })
            .collect();
        let as_though = obj
            .blocked
            .then(|| as_though_unblocked(s, attacker))
            .flatten();
        let unblocked_to = defender.filter(|_| as_though.is_some());
        // Rule 702.19c: damage equal to its loyalty, what other creatures
        // assign to it in this step included; deathtouch changes nothing.
        let over_planeswalker = match (defender, obj.attacking) {
            (Some(Target::Object(pw)), Some(AttackTarget::Planeswalker(_))) if over => {
                s.object(pw).map(|o| {
                    let loyalty = o.counter(&crate::object::CounterKind::Loyalty) as i32;
                    let left = (loyalty - assigned_by_others(pw)).max(0) as u32;
                    (left, Target::Player(o.controller))
                })
            }
            _ => None,
        };
        let mut damage = AttackerDamage {
            forced_unblocked: as_though == Some(true),
            amount: power as u32,
            blocked: obj.blocked,
            blockers,
            defender,
            trample: over || s.has_keyword(attacker, Keyword::Trample),
            unblocked_to,
            divided_among: vec![],
            undivided: false,
            over_planeswalker,
        };
        damage.unblock_if_forced();
        // Only a division of damage it would assign.
        if !damage.forced_unblocked
            && (damage.has_choice() || !damage.forced().is_empty())
            && let Some(player) = attack_target_controller(s, obj.attacking?)
        {
            let theirs = || {
                s.permanents()
                    .filter(|o| o.controller == player && s.is_creature(o.id))
                    .map(|o| Target::Object(o.id))
            };
            if may_divide_among_defenders(s, attacker) {
                damage.divided_among = std::iter::once(Target::Player(player))
                    .chain(theirs())
                    .collect();
            } else if !damage.blocked && may_damage_a_creature_instead(s, attacker) {
                damage.divided_among = theirs().collect();
                damage.undivided = true;
            }
        }
        Some(damage)
    }

    /// Rule 510.1d: a blocking creature assigns its damage to the attackers
    /// it's blocking (those still attacking), divided as its controller
    /// chooses among several. Its "blockers" are those attackers.
    fn of_blocker(s: &GameState, blocker: ObjectId, amount: u32) -> Option<Self> {
        let obj = s.object(blocker)?;
        if !obj.is_blocking() {
            return None;
        }
        let deathtouch = s.has_keyword(blocker, Keyword::Deathtouch);
        let blockers = obj
            .blocking
            .iter()
            .filter_map(|a| s.object(*a).filter(|o| o.is_attacking()))
            .map(|o| {
                let left = crate::engine::damage::lethal_damage_left(s, o.id, o.damage) as u32;
                (o.id, if deathtouch { left.min(1) } else { left })
            })
            .collect();
        Some(AttackerDamage {
            amount,
            blocked: true,
            blockers,
            defender: None,
            trample: false,
            unblocked_to: None,
            forced_unblocked: false,
            divided_among: vec![],
            undivided: false,
            over_planeswalker: None,
        })
    }

    /// Assigning it as though it weren't blocked, it's still divided
    /// between a planeswalker and its controller with trample over
    /// planeswalkers (rule 702.19c): the same as not being blocked.
    fn unblock_if_forced(&mut self) {
        if self.forced_unblocked && self.over_planeswalker.is_some() {
            self.forced_unblocked = false;
            self.blocked = false;
            self.blockers = vec![];
            self.unblocked_to = None;
        }
    }

    /// Rule 702.19c: whether some of it could go past the planeswalker it's
    /// attacking, once `lethal` is assigned to its blockers.
    fn beyond_planeswalker(&self, lethal: u32) -> bool {
        self.over_planeswalker
            .is_some_and(|(first, _)| self.amount > lethal + first)
    }

    /// Rule 702.19b: with trample, excess damage may go to what it attacks.
    fn trample_to(&self) -> Option<Target> {
        self.defender.filter(|_| self.trample)
    }

    /// What it's attacking, when damage may go there: with trample (once the
    /// blockers have lethal damage), or unblocked (510.1b).
    fn beyond_blockers(&self) -> Option<Target> {
        if self.blocked {
            self.trample_to()
        } else {
            self.defender
        }
    }

    /// Whether an effect says its controller "may" assign its damage in a
    /// way of its own.
    fn has_own_ways(&self) -> bool {
        !self.forced_unblocked && (self.unblocked_to.is_some() || !self.divided_among.is_empty())
    }

    /// Only those ways.
    fn own_ways(mut self) -> Self {
        self.blockers = vec![];
        self.trample = false;
        self.forced_unblocked = self.divided_among.is_empty();
        if !self.forced_unblocked {
            // All of it to one of those players is one of the ways.
            self.defender = self
                .unblocked_to
                .or_else(|| self.divided_among.first().copied());
            self.blocked = false;
        }
        self.unblock_if_forced();
        // Only what it would do as though it weren't blocked goes past a
        // planeswalker.
        self.over_planeswalker = self
            .over_planeswalker
            .filter(|_| matches!(self.defender, Some(Target::Object(_))));
        self
    }

    /// Every way but those.
    fn usual_ways(mut self) -> Self {
        self.unblocked_to = None;
        self.divided_among = vec![];
        self
    }

    /// Whether there is more than one legal way to assign the damage: two
    /// or more blockers to divide it among (510.1c), a trampler with damage
    /// beyond lethal for its one blocker (702.19b), or beyond the loyalty of
    /// the planeswalker nothing keeps it from (702.19c), or one an effect
    /// gives.
    fn has_choice(&self) -> bool {
        if (!self.blocked || self.blockers.is_empty()) && self.beyond_planeswalker(0) {
            return true;
        }
        !self.forced_unblocked && !self.divided_among.is_empty()
            // More than all of it to the one player it's attacking.
            && (self.blocked || self.divided_among != self.defender.as_slice())
            || !self.forced_unblocked
                && self.blocked
                && (self.unblocked_to.is_some()
                    || match self.blockers.as_slice() {
                        [] => false,
                        // The planeswalker it attacks is what blocks it.
                        [(id, lethal)] if self.defender == Some(Target::Object(*id)) => {
                            self.beyond_planeswalker(0) && self.amount > *lethal
                        }
                        [(_, lethal)] => self.trample_to().is_some() && self.amount > *lethal,
                        _ => true,
                    })
    }

    /// The assignment when there is only one legal way to make it.
    fn forced(&self) -> Vec<DamageAssignment> {
        let all = |target| {
            vec![DamageAssignment {
                target,
                amount: self.amount,
            }]
        };
        if self.forced_unblocked {
            return self.unblocked_to.map(all).unwrap_or_default();
        }
        match (self.blocked, self.blockers.as_slice()) {
            // Rule 510.1b: an unblocked creature damages what it's attacking.
            (false, _) => self.defender.map(all).unwrap_or_default(),
            // Rule 510.1c: a blocked creature with no blockers left assigns
            // no damage; 702.19d: unless it has trample.
            (true, []) => self.trample_to().map(all).unwrap_or_default(),
            // Rule 510.1c: exactly one blocker takes all of it.
            (true, [(blocker, _)]) => all(Target::Object(*blocker)),
            (true, _) => unreachable!("two or more blockers is a choice"),
        }
    }

    /// Rules 510.1c / 510.1e / 702.19b: is `assignment` a legal way to
    /// assign this creature's combat damage?
    fn check(&self, assignment: &[DamageAssignment]) -> Result<(), InvalidAction> {
        let invalid = |reason: crate::i18n::Message| Err(InvalidAction::InvalidChoice { reason });
        // As though it weren't blocked: all of it to what it's attacking
        // (rule 510.1b).
        if let Some(to) = self.unblocked_to
            && let [a] = assignment
            && a.target == to
            && a.amount == self.amount
        {
            return Ok(());
        }
        if self.forced_unblocked {
            return invalid(crate::i18n::msg!("errors-assign-as-though-unblocked"));
        }
        let given = |target: Target| -> u32 {
            assignment
                .iter()
                .filter(|a| a.target == target)
                .map(|a| a.amount)
                .sum()
        };
        // Divided as its controller chooses among the defending player and
        // any number of creatures they control.
        let named = || assignment.iter().filter(|a| a.amount > 0);
        let divided = named().all(|a| self.divided_among.contains(&a.target));
        let total: u32 = assignment.iter().map(|a| a.amount).sum();
        if total != self.amount {
            return invalid(crate::i18n::msg!(
                "errors-assign-exactly",
                amount = self.amount,
                total = total
            ));
        }
        for (i, a) in assignment.iter().enumerate() {
            if assignment[..i].iter().any(|b| b.target == a.target) {
                return invalid(crate::i18n::msg!(
                    "errors-listed-twice",
                    target = a.target.to_string()
                ));
            }
            let blocker = self
                .blockers
                .iter()
                .any(|(b, _)| Target::Object(*b) == a.target);
            let over = self.over_planeswalker.map(|(_, player)| player);
            if !divided
                && !blocker
                && Some(a.target) != self.beyond_blockers()
                && Some(a.target) != over
            {
                return invalid(crate::i18n::msg!(
                    "errors-not-blocking-or-attacked",
                    target = a.target.to_string()
                ));
            }
        }
        if divided {
            if self.undivided && named().count() > 1 {
                return invalid(crate::i18n::msg!("errors-assign-to-one-creature"));
            }
            return Ok(());
        }
        // Rule 702.19c: nothing to the planeswalker's controller unless it's
        // assigned damage equal to its loyalty.
        if let Some((first, player)) = self.over_planeswalker
            && given(player) > 0
            && let Some(planeswalker) = self.defender
            && given(planeswalker) < first
        {
            return invalid(crate::i18n::msg!(
                "errors-loyalty-before-player",
                object = planeswalker.to_string(),
                needed = first
            ));
        }
        // As though it weren't blocked: that's all there is to it.
        if self.unblocked_to.is_some()
            && let Some((_, player)) = self.over_planeswalker
            && named().all(|a| a.target == player || Some(a.target) == self.unblocked_to)
        {
            return Ok(());
        }
        // Rule 702.19b: nothing to the player or planeswalker unless every
        // blocker is assigned lethal damage. (What it attacks may be blocking
        // it too.)
        let blocks = |t: Target| self.blockers.iter().any(|(b, _)| Target::Object(*b) == t);
        let excess = named().any(|a| !blocks(a.target));
        if self.blocked && excess {
            for (blocker, lethal) in &self.blockers {
                if given(Target::Object(*blocker)) < *lethal {
                    return invalid(crate::i18n::msg!(
                        "errors-lethal-before-trample",
                        object = blocker.to_string(),
                        lethal = *lethal
                    ));
                }
            }
        }
        Ok(())
    }
}

/// Whether `id` deals combat damage in this combat damage step (rule 510.4:
/// first and double strikers in the first-strike step; in the regular one,
/// those that had neither as the first-strike step began, and those with
/// double strike now). So 702.4c: losing double strike after the first
/// step means no second hit; 702.4d: gaining it means one; 702.7c: gaining
/// first strike afterwards doesn't stop a creature from dealing damage, and
/// losing it doesn't let a first striker deal damage twice.
fn deals_damage_now(s: &GameState, id: ObjectId) -> bool {
    let fs = s.has_keyword(id, Keyword::FirstStrike);
    let ds = s.has_keyword(id, Keyword::DoubleStrike);
    if s.turn.step == Step::FirstStrikeCombatDamage {
        fs || ds
    } else {
        !s.turn.first_strikers.contains(&id) || ds
    }
}

fn attackers(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.is_attacking())
        .map(|o| o.id)
        .collect()
}

/// Rule 510.4: the attacking and blocking creatures with first strike or
/// double strike.
fn first_strikers(s: &GameState) -> Vec<ObjectId> {
    let _layers = s.layer_session();
    s.permanents()
        .filter(|o| o.in_combat())
        .filter(|o| {
            s.has_keyword(o.id, Keyword::FirstStrike) || s.has_keyword(o.id, Keyword::DoubleStrike)
        })
        .map(|o| o.id)
        .collect()
}

/// Rules 510.1 / 703.4k: the combat damage step begins with the active
/// player assigning each attacking creature's combat damage. Those with more
/// than one legal assignment are asked about one at a time.
pub(crate) fn begin_combat_damage(s: &mut GameState) -> turn::Flow {
    s.turn.damage_assigned.clear();
    if s.turn.step == Step::FirstStrikeCombatDamage {
        s.turn.first_strikers = first_strikers(s);
    }
    // Rule 510.1: the attacking player assigns first, then the defending
    // player, for blockers dividing damage among several attackers (510.1d).
    let blockers: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.is_blocking())
        .map(|o| o.id)
        .collect();
    // Rule 510.1a: those that would assign damage, some of them only once
    // turned face up (`face_down::turn_up_first`).
    let turned_up_first: Vec<ObjectId> = attackers(s)
        .into_iter()
        .chain(blockers.clone())
        .filter(|id| crate::mechanics::face_down::turns_up_first(s, *id))
        .collect();
    for id in turned_up_first {
        if deals_damage_now(s, id) && AttackerDamage::of(s, id).is_some_and(|d| d.amount > 0) {
            crate::mechanics::face_down::turn_up_first(s, id);
        }
    }
    s.turn.damage_assignment_pending = {
        let _layers = s.layer_session();
        attackers(s)
            .into_iter()
            .chain(blockers)
            .filter(|id| deals_damage_now(s, *id))
            .filter(|id| AttackerDamage::of(s, *id).is_some_and(|d| d.has_choice()))
            .collect()
    };
    loop {
        // Rules 702.19b-c: what others assigned meanwhile counts, so one that
        // had a single way to assign its damage may have a choice now.
        if s.turn.damage_assignment_pending.is_empty() {
            let next = {
                let _layers = s.layer_session();
                attackers(s)
                    .into_iter()
                    .filter(|id| deals_damage_now(s, *id))
                    .filter(|id| !s.turn.damage_assigned.iter().any(|(a, _)| a == id))
                    .find(|id| AttackerDamage::of(s, *id).is_some_and(|d| d.has_choice()))
            };
            s.turn.damage_assignment_pending.extend(next);
        }
        if s.turn.damage_assignment_pending.is_empty() {
            break;
        }
        let attacker = s.turn.damage_assignment_pending.remove(0);
        let mut d = AttackerDamage::of(s, attacker).expect("checked when the step began");
        let controller = s.object(attacker).unwrap().controller;
        // Rules 702.22j-k: with banding, the other player chooses how it's
        // assigned, a way its controller "may" assign it included (Rhox's
        // ruling).
        let banding = crate::mechanics::banding::damage_chooser(s, attacker);
        let mut player = banding.unwrap_or_else(|| damage_assigner(s, attacker));
        // Rules 510.1 / 109.5: another player assigns it, unless its
        // controller uses a way of assigning it an effect says they may.
        if banding.is_none() && player != controller && d.has_own_ways() {
            let question = Decision::EffectChoice {
                player: controller,
                choice: crate::state::EffectChoice::AssignItsDamageYourself {
                    attacker,
                    assigner: player,
                },
            };
            let own = ask(s, question, Shown::Now, |_, answer| match answer {
                GameAction::ChooseOption { option, .. } if *option <= 1 => Ok(*option == 1),
                _ => Err(InvalidAction::NoDecisionPending),
            });
            match own {
                None => return turn::Flow::Stop,
                Some(true) => {
                    player = controller;
                    d = d.own_ways();
                }
                Some(false) => d = d.usual_ways(),
            }
            if !d.has_choice() {
                damage_assigned(s, attacker, d.forced());
                continue;
            }
        }
        let question = Decision::AssignCombatDamage {
            player,
            attacker,
            amount: d.amount,
            blockers: d.blockers.clone(),
            trample_to: d.beyond_blockers(),
            as_though_unblocked: d.unblocked_to,
            divided_among: d.divided_among.clone(),
            undivided: d.undivided && !d.divided_among.is_empty(),
            over_planeswalker: d.over_planeswalker,
        };
        // Rule 510.1e: an illegal assignment is refused.
        let assignment = ask(s, question, Shown::Now, |_, answer| match answer {
            GameAction::AssignCombatDamage { assignment, .. } => {
                d.check(assignment)?;
                Ok(assignment.clone())
            }
            _ => Err(InvalidAction::NoDecisionPending),
        });
        let Some(assignment) = assignment else {
            return turn::Flow::Stop;
        };
        damage_assigned(s, attacker, assignment);
    }
    // Rule 510.2: once all are made.
    let events = combat_damage_events(s);
    deal_combat_damage(s, events);
    s.turn.damage_assigned.clear();
    // Rules 510.3 / 510.3a: triggers from the damage and from the
    // state-based actions that follow go on the stack as the active player
    // receives priority (117.5).
    give_priority(s, s.turn.active_player);
    turn::Flow::Stop
}

/// Rule 510.1: `attacker`'s controller assigned its combat damage so.
fn damage_assigned(s: &mut GameState, attacker: ObjectId, assignment: Vec<DamageAssignment>) {
    let desc: Vec<Arg> = assignment
        .iter()
        .filter(|a| a.amount > 0)
        .map(|a| {
            let to = match a.target {
                Target::Object(id) => s.name_arg(id),
                Target::Player(p) => s.player_arg(p),
                // Rejected by `check`.
                Target::Unchosen => msg!("list-nothing").into(),
            };
            msg!("log-assignment", amount = a.amount, target = to).into()
        })
        .collect();
    s.log(msg!(
        "log-assigns",
        card = s.name_arg(attacker),
        assignment = crate::engine::log::and_list(desc)
    ));
    s.turn.damage_assigned.push((attacker, assignment));
}

/// Rules 510 / 120.2a: the combat damage of this combat damage step, each
/// creature's equal to its power (510.4 decides who deals it). Attackers'
/// assignments come first (chosen, or the only legal one), then blockers'
/// (510.1); 506.4b: tapped status doesn't matter.
fn combat_damage_events(s: &GameState) -> Vec<damage::DamageEvent> {
    let _layers = s.layer_session();
    let mut assignments: Vec<(ObjectId, DamageTarget, i32)> = vec![];
    let to_damage_target = |t: Target| match t {
        Target::Object(id) => DamageTarget::Object(id),
        Target::Player(p) => DamageTarget::Player(p),
        // Assignments are checked (`AttackerDamage::check`): never here.
        Target::Unchosen => unreachable!("damage assigned to no target"),
    };
    for attacker in attackers(s) {
        if !deals_damage_now(s, attacker) {
            continue;
        }
        let chosen = s
            .turn
            .damage_assigned
            .iter()
            .find(|(a, _)| *a == attacker)
            .map(|(_, v)| v.clone());
        let Some(assignment) =
            chosen.or_else(|| AttackerDamage::of(s, attacker).map(|d| d.forced()))
        else {
            continue;
        };
        for a in assignment {
            assignments.push((attacker, to_damage_target(a.target), a.amount as i32));
        }
    }

    let blockers: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.is_blocking())
        .map(|o| o.id)
        .collect();
    for blocker in blockers {
        if !deals_damage_now(s, blocker) {
            continue;
        }
        // Rule 510.1d: a blocker deals its damage to the attacker(s) it
        // blocks: the chosen division, or the only legal one.
        let chosen = s
            .turn
            .damage_assigned
            .iter()
            .find(|(a, _)| *a == blocker)
            .map(|(_, v)| v.clone());
        let Some(assignment) =
            chosen.or_else(|| AttackerDamage::of(s, blocker).map(|d| d.forced()))
        else {
            continue;
        };
        for a in assignment {
            assignments.push((blocker, to_damage_target(a.target), a.amount as i32));
        }
    }

    assignments
        .into_iter()
        .map(|(source, target, amount)| (source, target, amount, true))
        .collect()
}

/// Rule 510.2: deals the combat damage `events` simultaneously.
fn deal_combat_damage(s: &mut GameState, events: Vec<damage::DamageEvent>) {
    // Rules 510.2 / 603.2c: combat damage is dealt simultaneously, one event.
    crate::engine::history::new_group(s);
    let before = s.history.this_turn.len();
    damage::deal_simultaneously(s, events);
    damage::dealt_at_once(s, before);
    // Rule 603.2c: "one or more players are dealt combat damage" triggers
    // once for the step's damage.
    let mut players: Vec<PlayerId> = vec![];
    for e in s.history.this_turn.since(before) {
        if let crate::event::GameEvent::DamageDealt {
            player: Some(p),
            combat: true,
            ..
        } = e
            && !players.contains(p)
        {
            players.push(*p);
        }
    }
    if !players.is_empty() {
        triggers::fire(
            s,
            crate::event::GameEvent::PlayersDealtCombatDamage { players },
        );
    }
}

/// Rules 509.1a-b: may `id` (controlled by `player`) block `attacker_id`,
/// whatever else blocks?
pub(crate) fn check_block(
    s: &GameState,
    player: PlayerId,
    id: ObjectId,
    attacker_id: ObjectId,
) -> Result<(), InvalidAction> {
    let _layers = s.layer_session();
    let obj = s.object(id).ok_or(InvalidAction::NoSuchObject(id))?;
    let illegal =
        |reason: crate::i18n::Message| InvalidAction::IllegalBlocker { object: id, reason };
    // Rule 509.1a: untapped creatures the defending player controls.
    if !obj.is_on_battlefield() || !s.characteristics_arc(id).is_some_and(|c| c.is_creature()) {
        return Err(illegal(crate::i18n::msg!(
            "errors-not-creature-on-battlefield"
        )));
    }
    if obj.controller != player {
        return Err(illegal(crate::i18n::msg!("errors-dont-control-it")));
    }
    if obj.tapped && !blocks_as_though_untapped(s, id) {
        return Err(illegal(crate::i18n::msg!("errors-its-tapped")));
    }
    // Rule 509.1a: the chosen creatures can't also be battles.
    if s.characteristics_arc(id)
        .is_some_and(|c| c.has_type(CardType::Battle))
    {
        return Err(illegal(crate::i18n::msg!("errors-battle-cant-block")));
    }
    if s.cant_block(id) {
        return Err(illegal(crate::i18n::msg!("errors-effect-cant-block")));
    }
    let attacker = s
        .object(attacker_id)
        .ok_or(InvalidAction::NoSuchObject(attacker_id))?;
    let attacking_me = attacker
        .attacking
        .and_then(|t| attack_target_controller(s, t))
        == Some(player);
    if !attacking_me {
        return Err(illegal(crate::i18n::msg!("errors-not-attacking-you")));
    }
    if s.cant_be_blocked(attacker_id) {
        return Err(illegal(crate::i18n::msg!("errors-unblockable")));
    }
    // "Can't be blocked by [filter]" / "can't block [filter]" (509.1b).
    if s.cant_be_blocked_by(attacker_id, id) {
        return Err(illegal(crate::i18n::msg!("errors-cant-be-blocked-by-it")));
    }
    // Rules 702.9b / 702.17b: flying can only be blocked by flying or reach
    // (or "as though it had reach" for this attacker).
    if s.has_keyword(attacker_id, Keyword::Flying)
        && !(s.has_keyword(id, Keyword::Flying)
            || s.has_keyword(id, Keyword::Reach)
            || s.blocks_as_though_reach(id, attacker_id))
    {
        return Err(illegal(crate::i18n::msg!("errors-attacker-flying")));
    }
    // Rules 702.16b / 702.16f: protection from a quality the blocker has.
    if targets::protected_from(s, attacker_id, Some(id)) {
        return Err(illegal(crate::i18n::msg!("errors-attacker-protection")));
    }
    let blocker = s
        .characteristics_arc(id)
        .unwrap_or_else(|| obj.card.clone());
    let artifact = blocker.has_type(CardType::Artifact);
    // Rule 702.13b: intimidate.
    if s.has_keyword(attacker_id, Keyword::Intimidate) && !artifact {
        let colors = s
            .characteristics_arc(attacker_id)
            .map(|c| c.colors.clone())
            .unwrap_or_default();
        if !blocker.colors.iter().any(|c| colors.contains(c)) {
            return Err(illegal(crate::i18n::msg!("errors-attacker-intimidate")));
        }
    }
    // Rule 702.36b: fear.
    if s.has_keyword(attacker_id, Keyword::Fear)
        && !artifact
        && !blocker.colors.contains(&crate::mana::Color::Black)
    {
        return Err(illegal(crate::i18n::msg!("errors-attacker-fear")));
    }
    // Rule 702.28b: shadow.
    if crate::mechanics::shadow::shadow_forbids_block(s, id, attacker_id) {
        return Err(illegal(crate::i18n::msg!("errors-shadow")));
    }
    // Rule 702.31b: horsemanship.
    if crate::mechanics::horsemanship::horsemanship_forbids_block(s, id, attacker_id) {
        return Err(illegal(crate::i18n::msg!("errors-attacker-horsemanship")));
    }
    // Rules 702.14c-d: landwalk, if the defending player controls a land of
    // that kind (the blocker's controller is the defending player).
    if let Some(land) =
        crate::mechanics::landwalk::landwalk_forbids_block(s, player, id, attacker_id)
    {
        return Err(illegal(crate::i18n::msg!(
            "errors-attacker-landwalk",
            land = crate::error::object_name(s, land)
        )));
    }
    Ok(())
}
