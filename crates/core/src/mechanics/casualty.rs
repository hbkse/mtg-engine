//! Casualty (rule 702.153): an optional additional cost and a triggered
//! ability of a spell.
//!
//! Rule 702.153a: "Casualty N" means "As an additional cost to cast this
//! spell, you may sacrifice a creature with power N or greater" and "When
//! you cast this spell, if a casualty cost was paid for it, copy it. If the
//! spell has any targets, you may choose new targets for the copy." The
//! sacrifice is named in the payment (`AdditionalCost::Casualty`) and paid
//! with the other costs (601.2h), through the extension points
//! `mechanics::declared_costs` / `mechanics::pay_declared_costs`; the
//! triggered half is the spell's own "when you cast this spell" ability
//! (113.6k), which it gets as it becomes cast only when the cost was paid
//! (so the intervening "if" holds by construction), and which triggers with
//! the rest (601.2i). A granted casualty ("each instant and sorcery spell
//! you cast has casualty 1", 610.5) is among the spell's abilities as it's
//! cast. Rule 702.153b: with several instances, each is paid separately
//! (one creature each) and copies the spell on its own.
//!
//! Casualty X (`Ability::casualty_x`): X is chosen as the spell is cast
//! (107.3a: the action's X, only when the cost is paid) and the creature
//! has power X or greater; its copy has the exceptions the card states
//! (707.9b: "the copy isn't legendary and has starting loyalty X", 306.5b).

use crate::ability::{Ability, CopyExceptions, Trigger};
use crate::action::{AdditionalCost, Payment};
use crate::effect::{Effect, Objects};
use crate::error::InvalidAction;
use crate::ids::{ObjectId, PlayerId};
use crate::state::GameState;

impl Ability {
    /// Casualty N (rule 702.153a).
    pub fn casualty(n: u32) -> Ability {
        Ability::Casualty(n)
    }

    /// Casualty X (rules 702.153a, 107.3a), the copy with the exceptions
    /// `except` and, with `starting_loyalty_x`, starting loyalty X (rules
    /// 707.9b, 306.5b): "Casualty X. The copy isn't legendary and has
    /// starting loyalty X."
    pub fn casualty_x(except: CopyExceptions, starting_loyalty_x: bool) -> Ability {
        Ability::CasualtyX {
            except,
            starting_loyalty_x,
        }
    }
}

/// A casualty cost paid: the creature sacrificed, the casualty N (X for
/// casualty X) and the exceptions of the copy it makes.
#[derive(Clone, Debug)]
pub(crate) struct Paid {
    creature: ObjectId,
    n: u32,
    copy: CopyExceptions,
    /// Casualty X (X chosen for it, 107.3a).
    pub(crate) x: bool,
}

/// A spell's instance of casualty: its N (X as chosen), its copy's
/// exceptions, and whether it's casualty X.
fn instances(abilities: &[Ability], x: u32) -> Vec<(u32, CopyExceptions, bool)> {
    abilities
        .iter()
        .filter_map(|a| match a {
            Ability::Casualty(n) => Some((*n, CopyExceptions::default(), false)),
            // Rules 707.9b / 306.5b: "has starting loyalty X", X as chosen.
            Ability::CasualtyX {
                except,
                starting_loyalty_x,
            } => {
                let mut copy = except.clone();
                if *starting_loyalty_x {
                    copy.starting_loyalty = Some(x);
                }
                Some((x, copy, true))
            }
            _ => None,
        })
        .collect()
}

/// The casualty costs the payment declares for a spell with these
/// abilities: each creature to sacrifice with the casualty N it pays for.
/// Rule 702.153b: each instance is paid on its own, so several instances
/// may each get a creature (at most one each). `x`: the value chosen for X
/// (casualty X's N, 107.3a).
pub(crate) fn declared(
    s: &GameState,
    player: PlayerId,
    abilities: &[Ability],
    payment: &Payment,
    x: u32,
) -> Result<Vec<Paid>, InvalidAction> {
    let mut named: Vec<ObjectId> = payment
        .additional
        .iter()
        .filter_map(|c| match c {
            AdditionalCost::Casualty(id) => Some(*id),
            _ => None,
        })
        .collect();
    if named.is_empty() {
        return Ok(vec![]);
    }
    let bad = |reason: crate::i18n::Message| Err(InvalidAction::CannotPayCost { reason });
    let mut instances = instances(abilities, x);
    if instances.is_empty() {
        return bad(crate::i18n::msg!("errors-no-casualty"));
    }
    if named.len() > instances.len() {
        return bad(crate::i18n::msg!(
            "errors-casualty-too-many",
            count = instances.len()
        ));
    }
    if (1..named.len()).any(|i| named[..i].contains(&named[i])) {
        return bad(crate::i18n::msg!("errors-casualty-twice"));
    }
    // Rule 702.153a: a creature you control with power N or greater. The
    // most powerful creatures go to the largest N (if any assignment of
    // creatures to instances works, this one does).
    let power = |id: ObjectId| s.power(id).unwrap_or(i32::MIN);
    for &creature in &named {
        let ok = s
            .object(creature)
            .is_some_and(|o| o.is_on_battlefield() && o.controller == player)
            && s.is_creature(creature)
            // Rule 101.2: not one that can't be sacrificed.
            && !s.cant_be_sacrificed(creature);
        if !ok {
            return bad(crate::i18n::msg!("errors-casualty-not-creature"));
        }
    }
    named.sort_by_key(|id| std::cmp::Reverse(power(*id)));
    instances.sort_by_key(|(n, _, _)| std::cmp::Reverse(*n));
    // Fewer creatures than instances: they pay the smallest ones.
    let instances = &instances[instances.len() - named.len()..];
    let paid: Vec<Paid> = named
        .into_iter()
        .zip(instances.iter().cloned())
        .map(|(creature, (n, copy, x))| Paid {
            creature,
            n,
            copy,
            x,
        })
        .collect();
    if let Some(p) = paid.iter().find(|p| power(p.creature) < p.n as i32) {
        let n = p.n;
        return bad(crate::i18n::msg!("errors-casualty-power", n = n));
    }
    Ok(paid)
}

/// Rule 601.2h: sacrifices the creatures declared for casualty.
pub(crate) fn pay(s: &mut GameState, declared: &[Paid]) -> Vec<ObjectId> {
    declared
        .iter()
        .filter_map(|p| crate::engine::zones::sacrifice(s, p.creature))
        .collect()
}

/// Rule 702.153a: the spell, cast with a casualty cost paid, has "when you
/// cast this spell, copy it", the copy with that casualty's exceptions
/// (707.9b); 702.153b: one such ability for each instance paid.
pub(crate) fn became_cast(s: &mut GameState, spell: ObjectId, declared: &[Paid]) {
    for p in declared {
        let copy = Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![],
            Effect::copy_spell(Objects::Triggering).copy_except(p.copy.clone()),
        )
        .with_text(&if p.x {
            "Casualty X".to_string()
        } else {
            format!("Casualty {}", p.n)
        });
        crate::engine::resolve::grant_until_end_of_turn(s, spell, copy);
    }
}
