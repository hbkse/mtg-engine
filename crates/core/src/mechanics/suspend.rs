//! Suspend (rule 702.62): "Suspend N—[cost]" is three abilities (702.62a):
//!
//! 1. From its owner's hand: "If you could begin to cast this card by
//!    putting it onto the stack from your hand, you may pay [cost] and exile
//!    it with N time counters on it. This action doesn't use the stack": a
//!    special action (116.2f, `GameAction::Suspend`, [`suspend`]). Whether
//!    the card could begin to be cast takes into account the card's type,
//!    flash and effects that stop it being cast (702.62c), not whether it
//!    could be finished: a card with no mana cost (118.6) or no legal
//!    target may be suspended. The keyword is `Ability::Suspend`, its count
//!    and cost a `SuspendCost` (`None` for "Suspend X—{X}...": X chosen with
//!    the action, at least 1).
//! 2. "At the beginning of your upkeep, if this card is suspended, remove a
//!    time counter from it": a triggered ability that works in exile
//!    (`Ability::triggered_in_exile`, with the intervening "if", 603.4).
//! 3. "When the last time counter is removed from this card, if it's
//!    exiled, you may play it without paying its mana cost if able. If you
//!    don't, it remains exiled. If you cast a creature spell this way, it
//!    gains haste until you lose control of the spell or the permanent it
//!    becomes": `Effect::PlayIfAble` (optional, free: 702.62d, an
//!    alternative cost, 118.9; a land given suspend is played as one of the
//!    player's land plays, 305.3) and then, for a creature spell cast this
//!    way (`Objects::CastThisWay`), haste for as long as its controller
//!    controls it (`ForAsLongAs::Matches`; the duration follows the spell to
//!    the permanent it becomes, 400.7a).
//!
//! `CardDefinition::suspend` / `suspend_x` write all three. A card is
//! suspended (702.62b) if it's in exile, has suspend and has a time counter
//! on it: `ObjectFilter::suspended()`. "[It] gains suspend" is
//! `Effect::GainSuspend`: a card in exile without suspend gains the
//! keyword's triggered abilities ([`gain_suspend`]). "Exile [this spell]
//! with N time counters on it" is `Effect::ExileAsItResolves` with
//! counters.

use crate::ability::{Ability, Keyword, KeywordAbility, SuspendCost, Trigger};
use crate::action::Payment;
use crate::card::CardDefinition;
use crate::effect::{Condition, Effect, ForAsLongAs, Objects};
use crate::engine::casting::{self, PaymentPurpose};
use crate::engine::zones;
use crate::error::InvalidAction;
use crate::i18n::{Arg, msg};
use crate::ids::{ObjectId, PlayerId};
use crate::mana::ManaCost;
use crate::object::CounterKind;
use crate::state::GameState;
use crate::target::{FilterZone, ObjectFilter};
use crate::zone::Zone;

impl CounterKind {
    /// A time counter (rules 702.62a, 702.63a).
    pub fn time() -> CounterKind {
        CounterKind::Named("time".to_string())
    }
}

impl ObjectFilter {
    /// "Suspended card" (rule 702.62b): a card in exile that has suspend
    /// and a time counter on it.
    pub fn suspended() -> ObjectFilter {
        ObjectFilter::card_in_exile()
            .with_keyword_ability(KeywordAbility::Suspend, true)
            .with_counter(CounterKind::time())
    }
}

impl CardDefinition {
    /// "Suspend N—[cost]" (rule 702.62a): the keyword and its two triggered
    /// abilities.
    pub fn suspend(self, count: u32, cost: &str) -> CardDefinition {
        self.with_suspend(Some(count), cost)
    }

    /// "Suspend X—[cost with {X}]. X can't be 0" (rules 702.62a, 107.3):
    /// N is the X chosen as it's suspended.
    pub fn suspend_x(self, cost: &str) -> CardDefinition {
        self.with_suspend(None, cost)
    }

    fn with_suspend(self, count: Option<u32>, cost: &str) -> CardDefinition {
        let cost = ManaCost::parse(cost).expect("bad suspend cost");
        let n = count.map_or("X".to_string(), |n| n.to_string());
        let keyword = format!("Suspend {n}—{cost}");
        let mut def = self.with_ability(Ability::Suspend(Some(SuspendCost { count, cost })));
        for a in triggered_abilities(&keyword) {
            def = def.with_ability(a);
        }
        def
    }
}

impl Effect {
    /// "[These cards] gain suspend" / "if it doesn't have suspend, it gains
    /// suspend" (rule 702.62a): each card in exile without suspend gains
    /// the keyword (its triggered abilities, which work in exile) for as
    /// long as it stays there.
    pub fn gain_suspend(what: Objects) -> Effect {
        Effect::GainSuspend(what)
    }

    /// "Exile [this spell] with N time counters on it" as its last
    /// instruction (rules 608.2n, 702.62a): exiled instead of put into its
    /// owner's graveyard; with suspend, it's then suspended (702.62b).
    pub fn exile_with_time_counters(spells: Objects, count: u32) -> Effect {
        Effect::ExileAsItResolves {
            spells,
            counters: vec![(CounterKind::time(), count)],
            plotted: false,
            optional: false,
            if_you_do: None,
        }
    }
}

/// Rule 702.62a: the keyword's second and third abilities, with `keyword`
/// ("Suspend 4—{U}", or "Suspend" when gained) as their text's keyword.
pub(crate) fn triggered_abilities(keyword: &str) -> [Ability; 2] {
    let this = || Objects::This;
    let upkeep = Ability::triggered_in_exile(
        Trigger::your_upkeep(),
        Some(Condition::Matches {
            what: this(),
            filter: ObjectFilter::suspended(),
        }),
        vec![],
        Effect::RemoveCounters {
            from: this(),
            counter: CounterKind::time(),
            count: crate::effect::Amount::Fixed(1),
        },
    )
    .with_text(&format!(
        "{keyword} (At the beginning of your upkeep, if this card is suspended, remove a time counter from it.)"
    ));
    // Rule 702.62a: "if you cast a creature spell this way, it gains haste
    // until you lose control of the spell or the permanent it becomes".
    let haste = Effect::when(
        Condition::Matches {
            what: Objects::CastThisWay,
            filter: ObjectFilter::spell().with_type(crate::card::CardType::Creature),
        },
        Effect::ForAsLongAs {
            condition: ForAsLongAs::Matches {
                what: Objects::CastThisWay,
                filter: ObjectFilter::in_zone(FilterZone::Any).you_control(),
            },
            effect: Box::new(Effect::gain_keyword(Objects::CastThisWay, Keyword::Haste)),
        },
    );
    let last = Ability::triggered_in_exile(
        Trigger::counters_removed(ObjectFilter::card_in_exile().this(), CounterKind::time(), true),
        Some(Condition::Matches {
            what: this(),
            filter: ObjectFilter::card_in_exile(),
        }),
        vec![],
        Effect::Sequence(vec![Effect::may_play_now(this(), true), haste]),
    )
    .with_text(&format!(
        "{keyword} (When the last time counter is removed from this card, if it's exiled, you may play it without paying its mana cost if able. If you don't, it remains exiled. If you cast a creature spell this way, it gains haste until you lose control of the spell or the permanent it becomes.)"
    ));
    [upkeep, last]
}

/// Rule 702.62a: the card's suspend ability usable from hand (its own or
/// one granted it there, 613.1f).
pub(crate) fn suspend_cost(s: &GameState, card: ObjectId) -> Option<SuspendCost> {
    s.ability_list(card).iter().find_map(|a| match a {
        Ability::Suspend(Some(c)) => Some(c.clone()),
        _ => None,
    })
}

/// For clients: the suspend cost of `card` in `player`'s hand ("{1}{U}",
/// with its count), when they could suspend it now (timing and effects
/// that stop it being cast, 702.62c; not whether they can pay).
pub fn suspend_offer(s: &GameState, player: PlayerId, card: ObjectId) -> Option<SuspendCost> {
    if s.object(card)?.zone != Zone::Hand(player) {
        return None;
    }
    let cost = suspend_cost(s, card)?;
    casting::could_begin_to_cast_from_hand(s, player, card).ok()?;
    Some(cost)
}

/// Rules 702.62a / 116.2f: `player` suspends `card` from their hand: if
/// they could begin to cast it (702.62c), they pay its suspend cost (with
/// X = `x` for "Suspend X", which can't be 0) and exile it with N time
/// counters on it.
pub(crate) fn suspend(
    s: &mut GameState,
    player: PlayerId,
    card: ObjectId,
    payment: &Payment,
    x: u32,
) -> Result<(), InvalidAction> {
    let obj = s.object(card).ok_or(InvalidAction::NoSuchObject(card))?;
    if obj.zone != Zone::Hand(player) {
        return Err(InvalidAction::WrongZone { object: card });
    }
    let name = obj.card.name.clone();
    let Some(SuspendCost { count, cost }) = suspend_cost(s, card) else {
        return Err(InvalidAction::InvalidChoice {
            reason: msg!("errors-no-suspend", card = Arg::name(&name)),
        });
    };
    casting::could_begin_to_cast_from_hand(s, player, card)?;
    // Rule 107.3: X is chosen as the cost is paid; "X can't be 0".
    let counters = match count {
        Some(n) => {
            if x > 0 {
                return Err(InvalidAction::UnexpectedX { x });
            }
            n
        }
        None if x == 0 => {
            return Err(InvalidAction::InvalidChoice {
                reason: msg!("errors-suspend-x-zero"),
            });
        }
        None => x,
    };
    if !payment.additional.is_empty() || payment.alternative.is_some() {
        return Err(InvalidAction::InvalidChoice {
            reason: msg!("errors-suspend-only-mana"),
        });
    }
    let cost = crate::engine::tap_to_pay::with_x(&cost, x);
    casting::pay_special_action_mana(
        s,
        player,
        &cost,
        0,
        payment,
        PaymentPurpose::Other,
        Some(card),
    )?;
    let exiled = zones::move_object(s, card, Zone::Exile).expect("card exists");
    s.log(msg!(
        "log-suspends",
        player = s.player_arg(player),
        card = Arg::name(name),
        count = counters
    ));
    // Rule 702.62a: "exile it with N time counters on it".
    if s.object(exiled).is_some_and(|o| o.zone == Zone::Exile) {
        crate::engine::resolve::put_counters(s, exiled, &CounterKind::time(), counters, player);
    }
    Ok(())
}

/// Rule 702.62a: "[it] gains suspend": `card`, in exile without suspend,
/// gains the keyword (with no hand ability) for as long as it stays there.
pub(crate) fn gain_suspend(s: &mut GameState, card: ObjectId) {
    let has = s
        .ability_list(card)
        .iter()
        .any(|a| KeywordAbility::Suspend.is(a));
    if has || s.object(card).is_none_or(|o| o.zone != Zone::Exile) {
        return;
    }
    let abilities = std::iter::once(Ability::Suspend(None)).chain(triggered_abilities("Suspend"));
    for a in abilities {
        let timestamp = s.next_timestamp;
        s.next_timestamp += 1;
        let origin = s.resolving_origin();
        s.continuous_effects.push(crate::state::ContinuousEffect {
            origin,
            kind: crate::state::ContinuousEffectKind::GainAbility(Box::new(a)),
            affected: vec![card],
            duration: crate::state::Duration::Permanent,
            timestamp,
            key: None,
        });
    }
}
