//! Assist (rule 702.132): "If the total cost to cast a spell with assist
//! includes a generic mana component, before you activate mana abilities
//! while casting it, you may choose another player. That player has a chance
//! to activate mana abilities. ... Before you begin to pay the total cost of
//! the spell, the player you chose may pay for any amount of the generic
//! mana in the spell's total cost" (702.132a).
//!
//! - The caster names the player in the payment (`AdditionalCost::Assist`)
//!   and no mana: once the total cost is known and the targets are chosen,
//!   that player is asked how much they pay (`Decision::Assist`), with their
//!   own mana abilities, and then the caster for the rest
//!   (`Decision::PayAssisted`), knowing what was paid.
//! - A caster who doesn't pay the rest hasn't cast the spell, and nobody
//!   has paid anything (rule 734.1, `engine::ask::rewound`).
//! - The mana the other player pays is spent to cast the spell like any
//!   other (rule 601.2h).

use crate::ability::{Ability, Keyword};
use crate::action::{AdditionalCost, GameAction, Payment};
use crate::engine::ask::{Shown, ask, stopped};
use crate::engine::casting::{
    PaymentPurpose, activate_mana_sources_on_stack, mana_ability_choice_of, pay_from_pool_from,
};
use crate::error::InvalidAction;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::{ManaCost, ManaSymbol, ManaUnit};
use crate::state::{Decision, GameState};
use crate::target::ObjectFilter;

impl Ability {
    /// Assist (rule 702.132a).
    pub fn assist() -> Ability {
        Ability::Keyword(Keyword::Assist)
    }
}

/// What another player's help leaves the caster to do.
pub(crate) enum Assisted {
    /// Nobody was asked to help.
    NotAsked,
    /// A question isn't answered yet, or the caster doesn't pay the rest:
    /// casting stops here.
    Stopped,
    /// The mana another player, `by`, paid, the rest of the cost, and the
    /// caster's payment with the mana they pay it with.
    Paid {
        by: PlayerId,
        units: Vec<ManaUnit>,
        rest: ManaCost,
        payment: Box<Payment>,
    },
}

/// The spell being cast and how its mana may be paid.
pub(crate) struct Casting<'a> {
    pub caster: PlayerId,
    pub spell: ObjectId,
    /// Its abilities as it's cast (610.5: granted ones included).
    pub abilities: &'a [Ability],
    pub payment: &'a Payment,
    /// The total cost, X included.
    pub cost: &'a ManaCost,
    pub contains_x: bool,
    /// "Spend only mana produced by [sources] to cast this spell."
    pub only_from: Option<&'a ObjectFilter>,
}

fn cannot_pay(reason: crate::i18n::Message) -> InvalidAction {
    InvalidAction::CannotPayCost { reason }
}

/// The payment an answer to `Decision::Assist` or `Decision::PayAssisted`
/// makes, mana only.
fn mana_payment(answer: &GameAction) -> Result<Option<Payment>, InvalidAction> {
    let GameAction::PayCost { payment, .. } = answer else {
        return Err(InvalidAction::NoDecisionPending);
    };
    match payment {
        Some(p)
            if p.additional
                .iter()
                .any(|c| mana_ability_choice_of(c).is_none()) =>
        {
            Err(cannot_pay(msg!("errors-assist-only-mana")))
        }
        payment => Ok(payment.clone()),
    }
}

/// Rule 702.132a: has the player named in the payment, if one is, pay for
/// any amount of the generic mana in the spell's total cost, and the caster
/// say how they pay the rest.
pub(crate) fn assisted(s: &mut GameState, casting: &Casting) -> Result<Assisted, InvalidAction> {
    let caster = casting.caster;
    let spell = casting.spell;
    let named: Vec<PlayerId> = casting.payment.each(|c| match c {
        AdditionalCost::Assist(p) => Some(*p),
        _ => None,
    });
    let helper = match named.as_slice() {
        [] => return Ok(Assisted::NotAsked),
        [p] if *p != caster && s.has_player(*p) && s.player(*p).in_game() => *p,
        _ => return Err(cannot_pay(msg!("errors-assist-another-player"))),
    };
    if !casting.abilities.contains(&Ability::assist()) {
        return Err(cannot_pay(msg!("errors-no-assist")));
    }
    let generic = casting.cost.most_generic();
    if generic == 0 {
        return Err(cannot_pay(msg!("errors-assist-no-generic")));
    }
    // The caster's mana abilities come after the other player's.
    if !casting.payment.mana_sources.is_empty() || casting.payment.pool.is_some() {
        return Err(cannot_pay(msg!("errors-assist-mana-later")));
    }
    let question = Decision::Assist {
        player: helper,
        caster,
        spell,
        generic,
    };
    let paid = ask(s, question, Shown::Now, |s, answer| {
        let Some(payment) = mana_payment(answer)? else {
            return Ok(vec![]);
        };
        if payment.times == 0 || payment.times > generic {
            return Err(cannot_pay(msg!("errors-assist-amount", max = generic)));
        }
        activate_mana_sources_on_stack(s, helper, &payment)?;
        let part = ManaCost::from(vec![ManaSymbol::Generic(payment.times)]);
        let paid = pay_from_pool_from(
            s,
            helper,
            &part,
            casting.contains_x,
            0,
            PaymentPurpose::Spell(spell),
            payment.pool.as_deref(),
            casting.only_from,
        )?;
        Ok(paid.units)
    });
    let Some(units) = paid else {
        return Ok(Assisted::Stopped);
    };
    if !units.is_empty() {
        s.log(msg!(
            "log-assists",
            player = s.player_arg(helper),
            mana = format!("{{{}}}", units.len()),
            card = s.name_arg(spell)
        ));
    }
    let paid = casting.cost.paid_for_by(vec![vec![]; units.len()]);
    let Some(rest) = paid else {
        return Err(cannot_pay(msg!("errors-assist-amount", max = generic)));
    };
    let question = Decision::PayAssisted {
        player: caster,
        spell,
        mana: rest.clone(),
    };
    let own = ask(s, question, Shown::Now, |_, answer| mana_payment(answer));
    let Some(own) = own else {
        return Ok(Assisted::Stopped);
    };
    // Rule 734.1: a caster who doesn't pay hasn't cast it.
    let Some(own) = own else {
        s.asking.rewound = true;
        debug_assert!(stopped(s));
        return Ok(Assisted::Stopped);
    };
    let mut payment = casting.payment.clone();
    payment.mana_sources = own.mana_sources;
    payment.pool = own.pool;
    payment.additional.extend(own.additional);
    Ok(Assisted::Paid {
        by: helper,
        units,
        rest,
        payment: Box::new(payment),
    })
}
