//! Banding (rule 702.22): `Keyword::Banding`, a static ability that
//! modifies the rules for combat (702.22a), and its special form "bands
//! with other [quality]" (702.22b), `Ability::BandsWithOther(quality)`.
//!
//! - 702.22c-d / 508.1e: the attacking player names the bands in the
//!   declaration (`GameAction::DeclareAttackers`' `bands`), checked with the
//!   rest of it ([`check`]): creatures with banding and up to one without,
//!   or creatures that all have the quality, at least one of which bands
//!   with others that have it ([`is_band`]); each creature in one band
//!   only, all of a band attacking the same thing. A client learns which
//!   creatures can band from `queries::band_options`.
//! - 702.22e-f: the band lasts for the rest of combat whatever its members'
//!   abilities become: each member holds the others' ids
//!   (`GameObject::banded_with`, [`form`]) until it's removed from combat
//!   (`combat::remove_from_combat`), and two creatures are in the same band
//!   while each holds the other ([`band_mates`]).
//! - 702.22g: the members stay separate permanents; nothing is shared.
//! - 702.22h-i: a creature that blocks one member blocks each of the
//!   others, and an effect that makes one blocked makes all of them blocked
//!   ([`spread_blocks`], called wherever a creature becomes blocked).
//! - 702.22j-k: who assigns the combat damage of a creature in combat with a
//!   creature with banding ([`damage_chooser`]): the defending player that
//!   of an attacker, the active player that of a blocker.
//! - 702.22m: several instances are redundant: only whether there's one is
//!   ever asked.
//! - 702.22b: an effect that makes a permanent lose banding makes it lose
//!   "bands with other" too (`layers::loses_keyword`); one that makes it
//!   lose "bands with other" leaves banding (`KeywordAbility::BandsWithOther`).

use crate::ability::{Ability, Keyword};
use crate::action::AttackDeclaration;
use crate::engine::asker::Asker;
use crate::engine::targets;
use crate::error::InvalidAction;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::state::GameState;
use crate::target::ObjectFilter;

impl Ability {
    /// Banding (rule 702.22a).
    pub fn banding() -> Ability {
        Ability::Keyword(Keyword::Banding)
    }

    /// "Bands with other [quality]" (rule 702.22b), the quality as a filter:
    /// `ObjectFilter::creature().supertype(Supertype::Legendary)` for "bands
    /// with other legendary creatures".
    pub fn bands_with_other(quality: ObjectFilter) -> Ability {
        Ability::BandsWithOther(quality)
    }
}

fn has_banding(s: &GameState, id: ObjectId) -> bool {
    s.has_keyword(id, Keyword::Banding)
}

/// The qualities `id` bands with others of, of those it has itself ("a
/// [quality] creature with 'bands with other [quality]'", rules 702.22c,
/// 702.22j-k).
fn own_qualities(s: &GameState, id: ObjectId) -> Vec<ObjectFilter> {
    s.ability_list(id)
        .iter()
        .filter_map(|a| match a {
            Ability::BandsWithOther(quality) => Some(quality.clone()),
            _ => None,
        })
        .filter(|quality| has_quality(s, quality, id, id))
        .collect()
}

/// Whether `id` has the quality `holder` bands with others of.
fn has_quality(s: &GameState, quality: &ObjectFilter, id: ObjectId, holder: ObjectId) -> bool {
    s.object(holder).is_some_and(|h| {
        targets::object_matches(s, quality, id, Asker::new(h.controller, Some(holder)))
    })
}

/// Rule 702.22c: whether `creatures` could be a band: one or more with
/// banding and up to one without; or all of a [quality], one or more of
/// them with "bands with other [quality]".
pub(crate) fn is_band(s: &GameState, creatures: &[ObjectId]) -> bool {
    let _layers = s.layer_session();
    let banding = creatures.iter().filter(|c| has_banding(s, **c)).count();
    if banding >= 1 && creatures.len() - banding <= 1 {
        return true;
    }
    creatures.iter().any(|holder| {
        own_qualities(s, *holder)
            .iter()
            .any(|q| creatures.iter().all(|c| has_quality(s, q, *c, *holder)))
    })
}

/// Rules 508.1e / 702.22c-d: checks the bands a declaration of attackers
/// announces.
pub(crate) fn check(
    s: &GameState,
    attackers: &[AttackDeclaration],
    bands: &[Vec<ObjectId>],
) -> Result<(), InvalidAction> {
    let mut banded: Vec<ObjectId> = vec![];
    for band in bands {
        let mut attacked = None;
        for id in band {
            let illegal = |reason| InvalidAction::IllegalAttacker {
                object: *id,
                reason,
            };
            let Some(declared) = attackers.iter().find(|d| d.attacker == *id) else {
                return Err(illegal(msg!("errors-band-not-attacking")));
            };
            if banded.contains(id) {
                return Err(illegal(msg!("errors-band-twice")));
            }
            banded.push(*id);
            if *attacked.get_or_insert(declared.target) != declared.target {
                return Err(illegal(msg!("errors-band-target")));
            }
        }
        if let Some(first) = band.first()
            && !is_band(s, band)
        {
            return Err(InvalidAction::IllegalAttacker {
                object: *first,
                reason: msg!("errors-band-illegal"),
            });
        }
    }
    Ok(())
}

/// Whether `creatures`, with none or more of the others in `attackers`, are
/// a band of two or more a declaration of `attackers` may announce: some
/// with banding and up to one without, or all of a [quality] an attacker
/// bands with others of (rule 702.22c), all attacking the same thing.
pub(crate) fn could_band(
    s: &GameState,
    attackers: &[AttackDeclaration],
    creatures: &[ObjectId],
) -> bool {
    let target = |id: &ObjectId| {
        attackers
            .iter()
            .find(|d| d.attacker == *id)
            .map(|d| d.target)
    };
    let Some(attacked) = creatures.first().and_then(target) else {
        return false;
    };
    if creatures.iter().any(|c| target(c) != Some(attacked)) {
        return false;
    }
    let together: Vec<ObjectId> = attackers
        .iter()
        .filter(|d| d.target == attacked)
        .map(|d| d.attacker)
        .collect();
    if together.len() < 2 {
        return false;
    }
    let without = creatures.iter().filter(|c| !has_banding(s, **c)).count();
    if without <= 1 && together.iter().any(|c| has_banding(s, *c)) {
        return true;
    }
    together.iter().any(|holder| {
        own_qualities(s, *holder).iter().any(|q| {
            let quality = |c: &ObjectId| has_quality(s, q, *c, *holder);
            creatures.iter().all(quality) && together.iter().filter(|c| quality(c)).count() >= 2
        })
    })
}

/// Rule 702.22e: the announced bands are formed as their creatures become
/// attacking creatures (one that didn't isn't in its band).
pub(crate) fn form(s: &mut GameState, bands: &[Vec<ObjectId>]) {
    for band in bands {
        let members: Vec<ObjectId> = band
            .iter()
            .copied()
            .filter(|id| s.object(*id).is_some_and(|o| o.is_attacking()))
            .collect();
        if members.len() < 2 {
            continue;
        }
        for id in &members {
            if let Some(o) = s.object_mut(*id) {
                o.banded_with = members.iter().copied().filter(|m| m != id).collect();
            }
        }
        let names = members.iter().map(|id| s.name_arg(*id)).collect();
        s.log(msg!(
            "log-attack-as-band",
            creatures = crate::engine::log::and_list(names)
        ));
    }
}

/// Rules 702.22e-f: the other creatures in the attacking creature `id`'s
/// band now, none of them removed from combat since it was formed.
pub(crate) fn band_mates(s: &GameState, id: ObjectId) -> Vec<ObjectId> {
    let Some(o) = s
        .object(id)
        .filter(|o| !o.banded_with.is_empty() && o.is_on_battlefield() && o.is_attacking())
    else {
        return vec![];
    };
    o.banded_with
        .iter()
        .copied()
        .filter(|mate| {
            s.object(*mate).is_some_and(|m| {
                m.is_on_battlefield() && m.is_attacking() && m.banded_with.contains(&id)
            })
        })
        .collect()
}

/// `Predicate::BandedWith`: whether the creature with `mates`
/// (`GameObject::banded_with`) and id `id` is in a band with a creature
/// matching the filter, that one as it is now or, once it has left the
/// battlefield, as it last existed (rule 608.2h).
pub(crate) fn banded_with_matching(
    s: &GameState,
    id: ObjectId,
    mates: &[ObjectId],
    with: &ObjectFilter,
    by: Asker,
) -> bool {
    mates.iter().any(|mate| {
        s.last_known_object(*mate)
            .is_some_and(|m| m.banded_with.contains(&id))
            && targets::matches_now_or_last_known(s, with, *mate, by)
    })
}

/// Rule 702.22h: `blocks` (each a blocker and the attacker it now blocks)
/// with those that follow from the attackers' bands, made: each blocker
/// blocks every other creature in that band too. Rule 702.22i: and what
/// became blocked (`newly_blocked`) makes its whole band blocked. Both
/// lists get what's added.
pub(crate) fn spread_blocks(
    s: &mut GameState,
    blocks: &mut Vec<(ObjectId, ObjectId)>,
    newly_blocked: &mut Vec<ObjectId>,
) {
    for (blocker, attacker) in blocks.clone() {
        for mate in band_mates(s, attacker) {
            let Some(b) = s.object_mut(blocker) else {
                continue;
            };
            if b.blocking.contains(&mate) {
                continue;
            }
            b.blocking.push(mate);
            blocks.push((blocker, mate));
            s.log(msg!(
                "log-blocks-band-mate",
                blocker = s.name_arg(blocker),
                attacker = s.name_arg(mate)
            ));
            if let Some(m) = s.object_mut(mate)
                && !m.blocked
            {
                m.blocked = true;
                newly_blocked.push(mate);
            }
        }
    }
    for attacker in newly_blocked.clone() {
        for mate in band_mates(s, attacker) {
            if let Some(m) = s.object_mut(mate)
                && !m.blocked
            {
                m.blocked = true;
                newly_blocked.push(mate);
            }
        }
    }
}

/// Rules 702.22j-k: the player who assigns `id`'s combat damage because of
/// banding, whoever would otherwise: for an attacking creature the
/// defending player, when a creature with banding blocks it, or a
/// [quality] creature with "bands with other [quality]" and another
/// [quality] creature do; for a blocking creature the active player, when
/// it blocks such creatures. Judged as the damage is assigned.
pub(crate) fn damage_chooser(s: &GameState, id: ObjectId) -> Option<PlayerId> {
    let o = s.object(id)?;
    let (against, chooser): (Vec<ObjectId>, PlayerId) = match o.attacking {
        Some(target) => (
            s.permanents()
                .filter(|b| b.blocking.contains(&id))
                .map(|b| b.id)
                .collect(),
            crate::engine::combat::attack_target_controller(s, target)?,
        ),
        None => (
            o.blocking
                .iter()
                .copied()
                .filter(|a| s.object(*a).is_some_and(|a| a.is_attacking()))
                .collect(),
            s.turn.active_player,
        ),
    };
    let _layers = s.layer_session();
    let banding = against.iter().any(|c| {
        has_banding(s, *c)
            || own_qualities(s, *c).iter().any(|q| {
                against
                    .iter()
                    .any(|other| other != c && has_quality(s, q, *other, *c))
            })
    });
    banding.then_some(chooser)
}

/// `attackers` in groups that a block takes together: the members of one
/// band, or one creature alone (rule 702.22h).
pub(crate) fn blocked_together(s: &GameState, attackers: &[ObjectId]) -> Vec<Vec<ObjectId>> {
    let mut groups: Vec<Vec<ObjectId>> = vec![];
    for a in attackers {
        match groups.iter_mut().find(|g| band_mates(s, g[0]).contains(a)) {
            Some(group) => group.push(*a),
            None => groups.push(vec![*a]),
        }
    }
    groups
}
