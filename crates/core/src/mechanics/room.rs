//! Split cards (rules 709.1-709.4) and Rooms (709.5-709.5j, the unlock
//! special action 116.2m).
//!
//! A split card is one card (709.2) with two halves, each with its own
//! name, mana cost, type line and rules text: `CardDefinition::split_card(id,
//! left, right)`, each half built like a card ("Cease // Desist": an
//! instant half and a sorcery half). A Room is a split card whose two
//! halves ("doors", 709.5j) share the type line `Enchantment — Room`
//! (709.5a): `CardDefinition::room(id, left, right)`, each half an
//! enchantment with the Room subtype and its own abilities.
//! `CardDefinition::split` keeps the halves (709.1), part of the copiable
//! values everywhere (709.5, 709.5b). Like a double-faced card it's a
//! layout, not a hook: the object's `card` holds the characteristics it
//! has where it is, and casting, moving and the layer system call this
//! module.
//!
//! Rules implemented here:
//! - 709.4 / 709.4a-c: in every zone but the stack, the card has both
//!   halves' characteristics combined: both names ("A // B", `names`), the
//!   combined mana cost (709.4b: its symbols kept separate; colors and mana
//!   value from it), each half's card types, supertypes and subtypes, and
//!   abilities (`with_halves`).
//! - 709.3 / 709.3a-b: the caster chooses which half to cast
//!   (`GameAction::CastSpell::half`); from the proposal on only that half
//!   exists (`begin_casting`), so only it is evaluated to see if it can be
//!   cast (its own type line deciding when: an instant half any time the
//!   caster has priority, a sorcery half at sorcery timing, 307.1), and
//!   it's the only half on the stack (`zones::move_object` keeps
//!   it there), though the card still has both halves (709.5b).
//! - 709.5 / 709.5c: on the battlefield a Room lacks the name, mana cost
//!   and rules text of each half without its unlocked designation
//!   (`GameObject::unlocked`), applied right after the copiable values are
//!   known (`permanent_characteristics`, from `layers::compute`): a fully
//!   locked Room has no name, mana value 0 and no color.
//! - 709.5d: it enters with the designation of the half cast as the spell
//!   it was (`cast_half`), and none otherwise.
//! - 709.5e / 116.2m: its controller may pay a locked half's mana cost to
//!   unlock it, a special action at sorcery timing (`unlock`), with "unlock
//!   costs you pay cost {1} less" (`StaticAbility::UnlockCostReduction`,
//!   118.7a) and mana restricted to unlocking doors (106.6,
//!   `SpecialActionKind::UnlockDoor`).
//! - 709.5f-g: "unlock" and "lock" instructions (`Effect::ChangeDoor`,
//!   `change_doors`): the player chooses among the locked (or unlocked)
//!   halves.
//! - 709.5h: "when you unlock this door" triggers whenever the half gets its
//!   designation, entering with it included (`GameEvent::DoorUnlocked`,
//!   `Trigger::unlocks_this_door`, `entered`); 709.5i: "fully unlock"
//!   when it gets the second designation, or both at once
//!   (`GameEvent::FullyUnlocked`, `Trigger::fully_unlocks`).

use crate::ability::{Ability, StaticAbility, Trigger, Who};
use crate::action::Payment;
use crate::card::{CardDefinition, OracleId, SplitCard, SplitHalf};
use crate::effect::{DoorChange, Effect, Objects};
use crate::engine::casting::{self, PaymentPurpose};
use crate::engine::triggers;
use crate::error::InvalidAction;
use crate::event::{EventFilter, EventKind, EventPredicate, GameEvent};
use crate::i18n::{Arg, msg};
use crate::ids::{ObjectId, PlayerId};
use crate::mana::{ManaCost, SpecialActionKind};
use crate::state::GameState;
use crate::target::{ObjectFilter, Predicate};
use std::sync::Arc;

impl CardDefinition {
    /// Rules 709.1 / 709.5 / 709.5a: a Room, a split card whose halves
    /// share the type line `Enchantment — Room`. Each half is built like a
    /// card (`CardDefinition::enchantment(ID, "Dazzling Theater",
    /// "{3}{W}").with_subtypes(&["Room"])` with its abilities); its oracle
    /// id becomes the card's (it's one card, 709.2). A half's "when you
    /// unlock this door" (`Trigger::unlocks_this_door`) is tied to that
    /// half here.
    pub fn room(oracle_id: OracleId, mut left: CardDefinition, mut right: CardDefinition) -> Self {
        for (half, card) in [(SplitHalf::Left, &mut left), (SplitHalf::Right, &mut right)] {
            for ability in card.abilities.iter_mut() {
                if let Ability::Triggered(t) = ability {
                    this_door_is(&mut t.trigger, half);
                }
            }
        }
        // Rule 709.5a: the shared type line, on both halves.
        Self::split_card(oracle_id, left, right)
    }

    /// Rules 709.1 / 709.2: a split card, one card with two halves side by
    /// side, each built like a card with its own name, mana cost, type line
    /// and rules text (`CardDefinition::instant(ID, "Cease", "{1}{B/G}")
    /// .spell(..)` and `CardDefinition::sorcery(ID, "Desist", ..)`); its
    /// oracle id becomes the card's. Cast, it is only the half chosen
    /// (709.3b, the half's own type line deciding when it may be cast);
    /// anywhere else both halves combined (709.4).
    pub fn split_card(oracle_id: OracleId, left: CardDefinition, right: CardDefinition) -> Self {
        let mut split = SplitCard {
            left,
            right,
            cast: None,
            fused: false,
        };
        for half in SplitHalf::BOTH {
            split.half_mut(half).oracle_id = Some(oracle_id.clone());
        }
        let mut card = split.left.clone();
        card.split = Some(Box::new(split));
        card.with_halves(&SplitHalf::BOTH)
    }

    /// Rule 709.5: a split card with the subtype Room.
    pub fn is_room(&self) -> bool {
        self.split.is_some() && self.subtypes.iter().any(|t| t == "Room")
    }

    /// The split card's characteristics with only these halves' names, mana
    /// costs and rules text (709.4: both; 709.3b: the half cast; 709.5: a
    /// Room's unlocked halves), its type line and anything else as they
    /// are. Unchanged for a card that isn't split.
    pub fn with_halves(&self, halves: &[SplitHalf]) -> CardDefinition {
        let mut card = self.clone();
        let Some(split) = self.split.as_deref() else {
            return card;
        };
        let has = |h: SplitHalf| halves.contains(&h);
        let parts: Vec<&CardDefinition> = SplitHalf::BOTH
            .into_iter()
            .filter(|h| has(*h))
            .map(|h| split.half(h))
            .collect();
        // Rule 709.4a: each half's name.
        card.name = parts
            .iter()
            .map(|p| p.name.as_str())
            .collect::<Vec<_>>()
            .join(" // ");
        // Rule 709.4b: the combined mana cost keeps each half's symbols.
        let symbols: Vec<_> = parts
            .iter()
            .filter_map(|p| p.mana_cost.as_ref())
            .flat_map(|c| c.symbols.iter().copied())
            .collect();
        card.mana_cost = parts
            .iter()
            .any(|p| p.mana_cost.is_some())
            .then_some(ManaCost::from(symbols));
        // Rules 202.2 / 709.4b: colors from that mana cost (and each half's
        // color indicator).
        let mut colors: Vec<_> = parts
            .iter()
            .flat_map(|p| p.colors.iter().copied())
            .collect();
        colors.sort();
        colors.dedup();
        card.colors = colors;
        // Rules 709.3b / 709.4: the type line of the half cast, or each
        // half's card types, supertypes and subtypes (an "Instant //
        // Sorcery" card is both in a hand). A Room's halves share theirs
        // (709.5a), which a locked Room keeps (709.5c).
        if !parts.is_empty() {
            card.supertypes = union(parts.iter().map(|p| &p.supertypes));
            card.types = union(parts.iter().map(|p| &p.types));
            card.subtypes = union(parts.iter().map(|p| &p.subtypes));
        }
        // Rule 709.4c: each half's abilities.
        card.abilities = parts
            .iter()
            .flat_map(|p| p.abilities.iter().cloned())
            .collect::<Vec<_>>()
            .into();
        card
    }
}

/// Every item of the lists, in order, each once.
fn union<'a, T: PartialEq + Clone + 'a>(lists: impl Iterator<Item = &'a Vec<T>>) -> Vec<T> {
    let mut all: Vec<T> = vec![];
    for item in lists.flatten() {
        if !all.contains(item) {
            all.push(item.clone());
        }
    }
    all
}

/// Rule 709.5h: ties "this door" in `trigger` to `half`.
fn this_door_is(trigger: &mut Trigger, half: SplitHalf) {
    match trigger {
        Trigger::On(filter) => {
            for p in &mut filter.when {
                if *p == EventPredicate::ThisDoor {
                    *p = EventPredicate::Door(half);
                }
            }
        }
        Trigger::AnyOf(triggers) => triggers.iter_mut().for_each(|t| this_door_is(t, half)),
        _ => {}
    }
}

impl Trigger {
    /// Rule 709.5h: "When you unlock this door": this permanent gets the
    /// unlocked designation of the half the ability is printed on, as it
    /// enters with it (709.5d) or afterwards. Written on a half of a
    /// `CardDefinition::room`.
    pub fn unlocks_this_door() -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::DoorUnlocked)
                .object(ObjectFilter::attached_self())
                .with(EventPredicate::ThisDoor),
        )
    }

    /// Rule 709.5i: "Whenever you fully unlock [a Room matching `what`]": it
    /// gets its second unlocked designation (or both at once), by you. The
    /// Room is `Objects::Triggering`.
    pub fn fully_unlocks(what: ObjectFilter) -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::FullyUnlocked)
                .by(Who::You)
                .object(what),
        )
    }
}

impl Effect {
    /// Rule 709.5f: "unlock a locked door of [Rooms]".
    pub fn unlock_door(what: Objects) -> Effect {
        Effect::ChangeDoor {
            what,
            change: DoorChange::Unlock,
        }
    }

    /// Rules 709.5f-g: "lock or unlock a door of [Rooms]".
    pub fn lock_or_unlock_door(what: Objects) -> Effect {
        Effect::ChangeDoor {
            what,
            change: DoorChange::LockOrUnlock,
        }
    }
}

/// Rule 709.3b: these characteristics are only the half cast.
/// Rule 709.4d: so are a fused split spell's (702.102b).
pub(crate) fn is_cast_half(card: &CardDefinition) -> bool {
    card.split
        .as_ref()
        .is_some_and(|s| s.cast.is_some() || s.fused)
}

/// Rule 709.5d: the half `card` (a spell's characteristics) was cast as.
pub(crate) fn cast_half(card: &CardDefinition) -> Option<SplitHalf> {
    card.split.as_ref().and_then(|s| s.cast)
}

/// Rules 709.3 / 709.3a-b / 601.2a: `card` is being cast as `half`: from
/// the proposal on it has only that half's characteristics (the card it
/// is kept in `original_card` for every other zone), so only that half is
/// evaluated to see whether and how it can be cast. A split card must be
/// cast as one of its halves; any other card as itself. Rule 709.3c: a
/// copy of a split card made to be cast (707.12) has both halves too, and
/// is cast the same way.
pub(crate) fn begin_casting(
    s: &mut GameState,
    card: ObjectId,
    half: Option<SplitHalf>,
    fused: bool,
) -> Result<(), InvalidAction> {
    let obj = s.object(card).ok_or(InvalidAction::NoSuchObject(card))?;
    let own = obj
        .original_card
        .clone()
        .unwrap_or_else(|| obj.card.clone());
    let split = own.split.is_some() && !obj.face_down;
    // Rule 702.102a: both halves at once, a fused split spell.
    if fused {
        if half.is_some() || !split {
            return Err(InvalidAction::InvalidChoice {
                reason: msg!("errors-cant-fuse", card = Arg::name(&own.name)),
            });
        }
        let spell = crate::mechanics::fuse::begin_casting(s, card, &own)?;
        if let Some(o) = s.object_mut(card) {
            o.card = Arc::new(spell);
            o.original_card = Some(own);
        }
        return Ok(());
    }
    match (split, half) {
        (false, None) => Ok(()),
        (false, Some(_)) => Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-not-split-card",
                card = crate::i18n::Arg::name(&own.name)
            ),
        }),
        (true, None) => Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-choose-half"),
        }),
        (true, Some(half)) => {
            let mut spell = own.with_halves(&[half]);
            if let Some(split) = spell.split.as_deref_mut() {
                split.cast = Some(half);
            }
            s.log(msg!(
                "log-cast-as-half",
                card = Arg::name(own.name.clone()),
                half = Arg::name(spell.name.clone())
            ));
            if let Some(o) = s.object_mut(card) {
                o.card = Arc::new(spell);
                o.original_card = Some(own);
            }
            Ok(())
        }
    }
}

/// Rules 709.4 / 709.5b: the whole card a split spell's characteristics
/// belong to (both halves combined), for a copy of the spell becoming a
/// token (707.10f); the card itself otherwise.
pub(crate) fn whole_card(card: CardDefinition) -> CardDefinition {
    if !is_cast_half(&card) {
        return card;
    }
    let mut whole = card.with_halves(&SplitHalf::BOTH);
    if let Some(split) = whole.split.as_deref_mut() {
        split.cast = None;
        split.fused = false;
    }
    whole
}

/// Rules 709.5 / 709.5c: a Room permanent's characteristics, given its
/// copiable values `card` and its unlocked designations: without a half's
/// designation it doesn't have that half's name, mana cost or rules text.
/// `None` for a permanent that isn't split.
pub(crate) fn permanent_characteristics(
    card: &CardDefinition,
    unlocked: &[SplitHalf],
) -> Option<CardDefinition> {
    card.split.as_ref()?;
    Some(card.with_halves(unlocked))
}

/// Rules 709.5h-i: `id` just entered the battlefield (`GameEvent::Entered`
/// was announced); with an unlocked designation (709.5d) it was unlocked
/// as it entered.
pub(crate) fn entered(s: &mut GameState, id: ObjectId) {
    let Some(obj) = s.object(id) else { return };
    if obj.unlocked.is_empty() {
        return;
    }
    let (player, doors) = (obj.controller, obj.unlocked.clone());
    announce_unlocked(s, id, player, &doors, true);
}

/// Rules 709.5h-i: `doors` of `id` got their unlocked designations (by
/// `player`); `fully`: it now has both and had neither of the others
/// before.
fn announce_unlocked(
    s: &mut GameState,
    id: ObjectId,
    player: PlayerId,
    doors: &[SplitHalf],
    fully: bool,
) {
    for door in doors {
        triggers::fire(
            s,
            GameEvent::DoorUnlocked {
                object: id,
                player,
                door: *door,
            },
        );
    }
    if fully && s.object(id).is_some_and(|o| o.unlocked.len() == 2) {
        triggers::fire(s, GameEvent::FullyUnlocked { object: id, player });
    }
}

/// Rules 709.5c / 709.5f-g: `door` of the Room `id` becomes unlocked (by
/// `player`) or locked. Unlocking a locked door announces it (709.5h) and,
/// if the other door was unlocked, the full unlock (709.5i).
pub(crate) fn set_door(
    s: &mut GameState,
    id: ObjectId,
    door: SplitHalf,
    unlocked: bool,
    player: PlayerId,
) {
    let Some(obj) = s.object_mut(id) else { return };
    let has = obj.unlocked.contains(&door);
    if has == unlocked {
        return;
    }
    if unlocked {
        obj.unlocked.push(door);
        obj.unlocked.sort_by_key(|h| *h == SplitHalf::Right);
    } else {
        obj.unlocked.retain(|h| *h != door);
    }
    let what = if unlocked { "unlocks" } else { "locks" };
    s.log(msg!(
        "log-door",
        player = s.player_arg(player),
        unlocks = what,
        door = match door {
            SplitHalf::Left => "left",
            SplitHalf::Right => "right",
        },
        card = s.name_arg(id)
    ));
    if unlocked {
        announce_unlocked(s, id, player, &[door], true);
    }
}

/// Whether `id` is a Room permanent (709.5): split copiable values on the
/// battlefield.
fn is_room_permanent(s: &GameState, id: ObjectId) -> bool {
    s.object(id)
        .is_some_and(|o| o.is_on_battlefield() && o.copiable_values().split.is_some())
}

/// Rules 709.5f-g / 608.2d: `change` to the doors of `rooms`, `player`
/// unlocking. A door named (`DoorChange::Set`) changes now; otherwise the
/// doors that can change are found, and with one it changes now, while
/// with several the result is the choice among them (an
/// `Effect::ChoiceOf` for the resolution to ask).
pub(crate) fn change_doors(
    s: &mut GameState,
    rooms: &[ObjectId],
    change: DoorChange,
    player: PlayerId,
) -> Option<Effect> {
    let mut options: Vec<(ObjectId, SplitHalf, bool)> = vec![];
    for &id in rooms {
        if !is_room_permanent(s, id) {
            continue;
        }
        let unlocked = s.object(id).map(|o| o.unlocked.clone()).unwrap_or_default();
        for door in SplitHalf::BOTH {
            let is_unlocked = unlocked.contains(&door);
            match change {
                DoorChange::Set {
                    door: d,
                    unlocked: u,
                } if d == door => options.push((id, door, u)),
                DoorChange::Unlock if !is_unlocked => options.push((id, door, true)),
                DoorChange::LockOrUnlock => options.push((id, door, !is_unlocked)),
                _ => {}
            }
        }
    }
    if matches!(change, DoorChange::Set { .. }) || options.len() == 1 {
        for (id, door, unlocked) in options {
            set_door(s, id, door, unlocked, player);
        }
        return None;
    }
    if options.is_empty() {
        return None;
    }
    Some(Effect::ChoiceOf(
        options
            .into_iter()
            .map(|(id, door, unlocked)| Effect::ChangeDoor {
                what: Objects::Matching(
                    ObjectFilter::permanent().with(Predicate::ObjectIn(vec![id])),
                ),
                change: DoorChange::Set { door, unlocked },
            })
            .collect(),
    ))
}

/// Rules 116.2m / 709.5e: the unlock cost `player` would pay for `door` of
/// the Room `id` now: that half's mana cost, less what "unlock costs you
/// pay cost {N} less" takes off its generic mana (118.7a). `None` if the
/// door can't be unlocked (not a locked door of a Room they control, or a
/// half with no mana cost).
pub fn unlock_cost(
    s: &GameState,
    player: PlayerId,
    id: ObjectId,
    door: SplitHalf,
) -> Option<ManaCost> {
    let obj = s.object(id)?;
    if !obj.is_on_battlefield() || obj.controller != player || obj.unlocked.contains(&door) {
        return None;
    }
    let card = obj.copiable_values();
    let mut cost = card.split.as_deref()?.half(door).mana_cost.clone()?;
    let less: u32 = s
        .static_sources()
        .filter(|src| src.controller == player)
        .flat_map(|src| s.active_statics(src))
        .map(|st| match st {
            StaticAbility::UnlockCostReduction { amount } => amount,
            _ => 0,
        })
        .sum();
    casting::reduce_generic(&mut cost, less);
    Some(cost)
}

/// Rules 709.5e / 116.2m: the special action: `player` pays the unlock
/// cost of the locked `door` of the Room `id` they control, any time they
/// have priority with an empty stack in a main phase of their turn, and
/// it gets that door's unlocked designation.
pub(crate) fn unlock(
    s: &mut GameState,
    player: PlayerId,
    id: ObjectId,
    door: SplitHalf,
    payment: &Payment,
) -> Result<(), InvalidAction> {
    if !is_room_permanent(s, id) {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-not-room"),
        });
    }
    if !casting::sorcery_timing_ok(s, player) {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-unlock-timing"),
        });
    }
    let Some(cost) = unlock_cost(s, player, id, door) else {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-not-locked-door"),
        });
    };
    if !payment.additional.is_empty() || payment.alternative.is_some() {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-unlock-only-cost"),
        });
    }
    casting::pay_special_action_mana(
        s,
        player,
        &cost,
        0,
        payment,
        PaymentPurpose::SpecialAction(SpecialActionKind::UnlockDoor),
        Some(id),
    )?;
    set_door(s, id, door, true, player);
    Ok(())
}
