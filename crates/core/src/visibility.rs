//! Hidden information: who may see each object.
//!
//! The engine always works on the whole state; what a player may see of it
//! is derived here, for clients ([`GameState::visible_to`],
//! [`GameState::view_for`]).
//!
//! The defaults follow the zones, and nothing is stored for them:
//! - 400.2: the graveyard, battlefield, stack, exile and command zones are
//!   public: every player sees the cards' faces there, except for cards a
//!   rule or effect has face down.
//! - 401.2: nobody may look at the cards in a library, except the top card
//!   when its owner plays with it revealed (401.5, to everyone,
//!   `StaticAbility::PlayWithTopCardRevealed`) or may look at it (401.5, to
//!   its owner, `StaticAbility::MayLookAtTopOfLibrary`).
//! - 402.3: a player may look at their own hand, not at another player's,
//!   unless its owner plays with it revealed (701.20a,
//!   `StaticAbility::PlayWithHandRevealed`).
//! - 708.5: a face-down spell or permanent is seen by its controller only;
//!   708.9: at the end of the game every one is revealed.
//! - 406.3: a card exiled face down is seen by nobody, except a player an
//!   effect lets look at it: the owner of a foretold card (702.143c), and a
//!   player an effect lets play it (406.3b: only a player who may look at
//!   it may cast it, so every such permission lets them look), and the
//!   controller of the permanent that hid it away (702.75a).
//!
//! Exceptions are stored on the object only when an effect makes one
//! (`GameObject::revealed`, [`Reveal`]), so the state stays small: revealing
//! a card shows it to every player (701.20a), looking at one shows it to one
//! (701.20e). Each lasts as long as the rules say ([`RevealEnds`]); moving
//! the object ends it anyway, since it's then a new object (400.7).
//!
//! A player who controls another sees what that player sees of the game
//! (724.4), and learns the library cards they see meanwhile.
//!
//! Knowing a library card is kept apart from seeing it
//! (`GameObject::known_to`, [`GameState::knows`]). A player who looked at a
//! library card, saw it revealed, or saw it before it was put into a
//! library may no longer look at it (401.2, 701.20a), but nothing makes
//! them forget it: they know it while it stays in that library, until the
//! library is shuffled (701.24a; 701.20d for reveals) or the card leaves it
//! (400.7). The rules never ask what a player knows, so this is no
//! permission to look and the engine plays nothing from it: only
//! `view_for` shows those cards to that player, for the client. It's
//! made where it happens: a look or a reveal of a library card (`show`), a
//! card entering a library from where the player could see it (the zone
//! change, `learn`), and a searched card put on top after the shuffle
//! (`learn`); several cards put into a library together keep their order
//! known only to whoever arranged them (401.4, `placed_together`).

use crate::card::CardDefinition;
use crate::engine::asker::Asker;
use crate::i18n::{Arg, Message, msg};
use crate::ids::{ObjectId, PlayerId};
use crate::state::{Decision, EffectChoice, FoundCard, GameState};
use crate::zone::Zone;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// A player (or every player) who may see an object beyond the zone's
/// default, and until when (rules 701.20a, 701.20e, 406.3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Reveal {
    /// `None`: every player (the card was revealed, 701.20a); `Some`: only
    /// that player (they looked at it, 701.20e).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<PlayerId>,
    pub until: RevealEnds,
}

/// How long a [`Reveal`] lasts.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub enum RevealEnds {
    /// Rule 701.20a: for as long as it takes to complete the effect (or the
    /// triggered ability revealing it triggered): until a player next
    /// receives priority.
    Effect,
    /// Rule 701.20a: revealed to cast a spell or activate an ability (a
    /// cost): until that spell or ability, by its id on the stack, leaves
    /// the stack (702.49b).
    SpellLeavesStack(ObjectId),
    /// Rule 406.3: for as long as the object stays where it is (a player
    /// who looked at a card and exiled it face down may keep looking at it
    /// while it remains exiled). A new object elsewhere (400.7); 701.20d: a
    /// shuffled library card stops being revealed.
    LeavesZone,
}

/// Shows `cards` to `to` (every player when `None`) until `until` (rules
/// 701.20a reveal, 701.20e look). Cards `to` may already see aren't marked.
pub(crate) fn show(s: &mut GameState, cards: &[ObjectId], to: Option<PlayerId>, until: RevealEnds) {
    let players: Vec<PlayerId> = match to {
        // Rule 724.4: whoever controls them sees it too.
        Some(p) => s.players_in_game().filter(|q| s.sees_for(*q, p)).collect(),
        None => s.players_in_game().collect(),
    };
    for &id in cards {
        // A library card looked at or revealed stays known (401.2: nobody
        // may look at it afterwards, but whoever saw it knows it).
        learn(s, id, &players);
        named_to(s, id, &players);
        let seen = match to {
            Some(p) => s.sees_themselves(id, p),
            None => s.players_in_game().all(|p| s.sees_themselves(id, p)),
        };
        if seen {
            continue;
        }
        let reveal = Reveal { to, until };
        if let Some(o) = s.object_mut(id)
            && !o.revealed.contains(&reveal)
        {
            o.revealed.push(reveal);
        }
    }
}

/// The players who see `object` now or know it (`GameState::knows`).
pub(crate) fn knowers(s: &GameState, object: ObjectId) -> Vec<PlayerId> {
    s.players_in_game()
        .filter(|p| s.knows(object, *p))
        .collect()
}

/// Rule 406.3: the players who may look at `object`, for a card in exile face
/// down, as marks its last known information keeps once it has moved on
/// (what let them look at it may be gone by then).
pub(crate) fn seen_face_down_in_exile(s: &GameState, object: ObjectId) -> Vec<Reveal> {
    if !s
        .object(object)
        .is_some_and(|o| o.face_down && o.zone == Zone::Exile)
    {
        return vec![];
    }
    s.players_in_game()
        .filter(|p| s.visible_to(object, *p))
        .map(|p| Reveal {
            to: Some(p),
            until: RevealEnds::LeavesZone,
        })
        .collect()
}

/// `name` as the log keeps it for a card only `knowers` know: hidden from
/// the others (`Arg::HiddenName`), plain when everyone knows it.
pub(crate) fn name_known_to(
    s: &GameState,
    name: Arg,
    knowers: Vec<PlayerId>,
    object: Option<ObjectId>,
) -> Arg {
    match name {
        Arg::Name(name) if s.players_in_game().any(|p| !knowers.contains(&p)) => Arg::HiddenName {
            name,
            known_to: knowers,
            object,
        },
        name => name,
    }
}

/// The name of `old`, which just became `new` in another zone, as the log
/// says it moved: to the players who knew it before (`knew`) or know it
/// now. One now in a public zone (400.2) is named to everyone, also where
/// the log named it just before ("[player] discards [card]").
pub(crate) fn moved_name(
    s: &mut GameState,
    old: &crate::object::GameObject,
    new: ObjectId,
    knew: &[PlayerId],
) -> Arg {
    let to_hidden = s
        .object(new)
        .is_some_and(|o| matches!(o.zone, Zone::Hand(_) | Zone::Library(_)));
    if to_hidden {
        let mut players = knowers(s, new);
        players.extend(knew);
        return name_known_to(s, old.name_arg(), players, None);
    }
    if !old.face_down {
        let everyone: Vec<PlayerId> = s.players_in_game().collect();
        named_to(s, old.id, &everyone);
    }
    old.name_arg()
}

/// Rule 406.3: `card` was just exiled face down. The log (`logged` before
/// it moved) names it only to the players who knew it before (`knew`).
pub(crate) fn exiled_unseen(
    s: &mut GameState,
    card: ObjectId,
    knew: &[PlayerId],
    logged: &[Message],
) {
    s.log[..logged.len()].clone_from_slice(logged);
    let moved = Arg::from(card.to_string());
    for i in logged.len()..s.log.len() {
        if s.log[i].args.get("new_id") == Some(&moved)
            && let Some(name) = s.log[i].args.remove("card")
        {
            let name = name_known_to(s, name, knew.to_vec(), None);
            s.log[i].args.insert("card".to_string(), name);
        }
    }
}

/// `players` see the card `object` now, so the log's entries of this
/// `apply` that name it name it to them.
fn named_to(s: &mut GameState, object: ObjectId, players: &[PlayerId]) {
    let everyone: Vec<PlayerId> = s.players_in_game().collect();
    for arg in s.log.iter_mut().flat_map(|m| m.args.values_mut()) {
        let Arg::HiddenName {
            name,
            known_to,
            object: Some(named),
        } = arg
        else {
            continue;
        };
        if *named != object {
            continue;
        }
        known_to.extend(players);
        if everyone.iter().all(|p| known_to.contains(p)) {
            *arg = Arg::name(std::mem::take(name));
        }
    }
}

/// The log as `viewer` may read it: "a card" for each card they didn't
/// know, and nothing (its ids included) that would tell which one moved.
fn hide_names(log: &mut [Message], viewer: PlayerId) {
    for m in log {
        let mut hidden = false;
        for arg in m.args.values_mut() {
            match arg {
                Arg::HiddenName { known_to, .. } if !known_to.contains(&viewer) => {
                    hidden = true;
                    *arg = msg!("log-hidden-card").into();
                }
                Arg::HiddenName { name, .. } => *arg = Arg::name(std::mem::take(name)),
                Arg::Message(m) => hide_names(std::slice::from_mut(m), viewer),
                _ => {}
            }
        }
        if hidden && matches!(m.key.as_str(), "log-moves" | "log-moves-too") {
            m.key = "log-moves-hidden".to_string();
            m.args.retain(|k, _| k == "from" || k == "to");
        }
    }
}

/// `players` know the library card `card` from now on (see the module
/// doc). Does nothing for an object that isn't in a library.
pub(crate) fn learn(s: &mut GameState, card: ObjectId, players: &[PlayerId]) {
    if let Some(o) = s.object_mut(card)
        && matches!(o.zone, Zone::Library(_))
    {
        for p in players {
            if !o.known_to.contains(p) {
                o.known_to.push(*p);
            }
        }
    }
}

/// Who arranged several cards put into a library at once (rule 401.4).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum Arranged {
    /// Each card's owner arranged theirs (401.4: "the owner of those
    /// cards may arrange them in any order").
    ByOwner,
    /// This player ("put them ... in any order").
    By(PlayerId),
    /// A random order nobody chose.
    Randomly,
}

/// Rule 401.4: `cards` were put into libraries together, in an order
/// `arranged` chose and the library's owner doesn't reveal: where two or
/// more of them went into one library, which is which is known only to
/// whoever arranged them (nobody, for a random order), whatever the others
/// saw of them before.
pub(crate) fn placed_together(s: &mut GameState, cards: &[ObjectId], arranged: Arranged) {
    let library_of = |s: &GameState, id: ObjectId| match s.object(id).map(|o| o.zone) {
        Some(Zone::Library(owner)) => Some(owner),
        _ => None,
    };
    for &id in cards {
        let Some(library) = library_of(s, id) else {
            continue;
        };
        let together = cards
            .iter()
            .filter(|c| library_of(s, **c) == Some(library))
            .count();
        if together < 2 {
            continue;
        }
        let arranger = match arranged {
            Arranged::ByOwner => Some(library),
            Arranged::By(p) => Some(p),
            Arranged::Randomly => None,
        };
        // Rules 724.4 / 724.5: whoever controls the arranger arranged them.
        let arrangers: Vec<PlayerId> = arranger.map_or(vec![], |a| {
            s.players_in_game().filter(|p| s.sees_for(*p, a)).collect()
        });
        if let Some(o) = s.object_mut(id) {
            o.known_to.retain(|p| arrangers.contains(p));
        }
    }
}

/// Ends the reveals `ends` says have lasted long enough.
fn end_reveals(s: &mut GameState, ends: impl Fn(&RevealEnds) -> bool) {
    let marked: Vec<ObjectId> = s
        .objects
        .iter()
        .filter(|(_, o)| o.revealed.iter().any(|r| ends(&r.until)))
        .map(|(id, _)| *id)
        .collect();
    for id in marked {
        if let Some(o) = s.object_mut(id) {
            o.revealed.retain(|r| !ends(&r.until));
        }
    }
}

/// Rule 701.20a: a player is about to receive priority, so every effect
/// that revealed a card, or let a player look at one, is complete.
pub(crate) fn effects_complete(s: &mut GameState) {
    end_reveals(s, |u| *u == RevealEnds::Effect);
    keep_looking(s);
}

/// Rule 406.3: once a player may look at a card exiled face down, they may
/// keep looking at it while it stays there, whatever let them.
fn keep_looking(s: &mut GameState) {
    let looked: Vec<(ObjectId, PlayerId)> = (s.exile.iter())
        .filter_map(|id| s.object(*id))
        .filter(|o| o.face_down)
        .flat_map(|o| s.players_in_game().map(move |p| (o, p)))
        // A foretold card is its owner's to look at anyway (702.143c).
        .filter(|(o, p)| o.foretold_turn.is_none() || o.owner != *p)
        .filter(|(o, p)| s.sees_themselves(o.id, *p))
        .map(|(o, p)| (o.id, p))
        .collect();
    for (id, player) in looked {
        let keeps = Reveal {
            to: Some(player),
            until: RevealEnds::LeavesZone,
        };
        if let Some(o) = s.object_mut(id)
            && !o.revealed.contains(&keeps)
        {
            o.revealed.push(keeps);
        }
    }
}

/// Rule 701.20a: `spell` (a spell, or an ability by its stack id) left the
/// stack; cards revealed to cast or activate it stop being revealed.
pub(crate) fn spell_left_stack(s: &mut GameState, spell: ObjectId) {
    end_reveals(s, |u| *u == RevealEnds::SpellLeavesStack(spell));
}

/// The card `card`, whose costs revealed cards, became the spell `spell`
/// (a new object on the stack, 400.7), or the ability of `card` whose costs
/// revealed them became the object `spell` on the stack: the cards stay
/// revealed until that spell or ability leaves the stack (701.20a,
/// 702.49b).
pub(crate) fn became_spell(s: &mut GameState, card: ObjectId, spell: ObjectId) {
    let marked: Vec<ObjectId> = s
        .objects
        .iter()
        .filter(|(_, o)| {
            o.revealed
                .iter()
                .any(|r| r.until == RevealEnds::SpellLeavesStack(card))
        })
        .map(|(id, _)| *id)
        .collect();
    for id in marked {
        if let Some(o) = s.object_mut(id) {
            for r in &mut o.revealed {
                if r.until == RevealEnds::SpellLeavesStack(card) {
                    r.until = RevealEnds::SpellLeavesStack(spell);
                }
            }
        }
    }
}

/// Rule 701.20d: `player`'s library was shuffled; its revealed cards stop
/// being revealed. Rule 701.24a: randomized, none of its cards is known
/// any more (`GameObject::known_to`).
pub(crate) fn library_shuffled(s: &mut GameState, player: PlayerId) {
    let library = s.player(player).library.clone();
    for id in library {
        if s.object(id)
            .is_some_and(|o| !o.revealed.is_empty() || !o.known_to.is_empty())
            && let Some(o) = s.object_mut(id)
        {
            o.revealed.clear();
            o.known_to.clear();
        }
    }
}

impl GameState {
    /// Rules 708.5 / 731.2e: whether `player` may look at the face-down
    /// components of the merged permanent `o`, whichever is on top.
    pub(crate) fn may_look_under(&self, o: &crate::object::GameObject, player: PlayerId) -> bool {
        (o.face_down && self.knows(o.id, player))
            || self.is_finished()
            || o.controller == player
            || self.sees_for(player, o.controller)
            || self.may_look_at(o.id, player)
    }

    /// An exception to rules 708.5 and 401.2: a static ability of a
    /// permanent `player` controls, or one an effect gave them (113.1b),
    /// lets them look at this object ("you may look at face-down creatures
    /// your opponents control any time", "you may look at the top card of
    /// their library any time": `StaticAbility::MayLookAt`).
    fn may_look_at(&self, object: ObjectId, player: PlayerId) -> bool {
        self.player_statics_with_sources(player, |st| {
            matches!(st, crate::ability::StaticAbility::MayLookAt(_))
        })
            .iter()
            .any(|(st, _, source)| {
                matches!(st, crate::ability::StaticAbility::MayLookAt(filter)
                    if crate::engine::targets::object_matches(self, filter, object, Asker::new(player, *source)))
            })
    }

    /// Rule 406.3: whether `player` was instructed or allowed to look at
    /// `object` (an effect revealed it or let them look at it, or a static
    /// ability lets them), so that exiling it face down lets them keep
    /// looking. Seeing one's own hand, or a hand played revealed, is the
    /// zone's default, not such an instruction.
    pub(crate) fn looked_at_by_instruction(&self, object: ObjectId, player: PlayerId) -> bool {
        let Some(o) = self.object(object) else {
            return false;
        };
        o.revealed.iter().any(|r| r.to.is_none_or(|p| p == player))
            || match o.zone {
                Zone::Library(owner) => {
                    self.player(owner).library.first() == Some(&object)
                        && (self.top_card_revealed(owner)
                            || (owner == player && self.may_look_at_top_of_library(owner)))
                }
                _ => false,
            }
            || self.may_look_at(object, player)
    }

    /// Whether `player` may see `object`'s face (its identity and
    /// characteristics) now: by the zone's default (rules 400.2, 401.2,
    /// 401.5, 402.3, 406.3, 702.143c, 708.5, 708.9), or because an effect
    /// revealed it or let them look at it (701.20a, 701.20e;
    /// `GameObject::revealed`), or because a player they control may see it
    /// (724.4: not a card outside the game). An object that doesn't exist
    /// is seen by nobody.
    pub fn visible_to(&self, object: ObjectId, player: PlayerId) -> bool {
        self.sees_themselves(object, player)
            || (self
                .object(object)
                .is_some_and(|o| !matches!(o.zone, Zone::Outside(_)))
                && self
                    .players_controlled_by(player)
                    .into_iter()
                    .any(|p| self.sees_themselves(object, p)))
    }

    /// Rule 724.4: whether `viewer` sees what `player` may see of the game:
    /// they're that player, or control them.
    pub(crate) fn sees_for(&self, viewer: PlayerId, player: PlayerId) -> bool {
        viewer == player || self.players_controlled_by(viewer).contains(&player)
    }

    /// `visible_to`, but for what `player` sees only through a player they
    /// control.
    fn sees_themselves(&self, object: ObjectId, player: PlayerId) -> bool {
        let Some(o) = self.object(object) else {
            return false;
        };
        if o.revealed.iter().any(|r| r.to.is_none_or(|p| p == player)) {
            return true;
        }
        // Rules 601.2a / 700.2e: a spell being cast is on the stack already,
        // for the opponent who chooses its mode or a target.
        if matches!(&self.pending,
            Some(Decision::ChooseSpellMode { spell: cast, .. }
                | Decision::Assist { spell: cast, .. }
                | Decision::PayAssisted { spell: cast, .. }
                | Decision::ChooseTargetOfOpponentsChoice { source: cast, .. }) if *cast == object)
        {
            return !o.face_down || o.controller == player;
        }
        match o.zone {
            // Rules 401.2 / 401.5: the top card only, revealed to everyone
            // or looked at by its owner.
            Zone::Library(owner) => {
                self.player(owner).library.first() == Some(&object)
                    && (self.top_card_revealed(owner)
                        || (owner == player && self.may_look_at_top_of_library(owner)))
                    // "You may look at the top card of their library any
                    // time".
                    || self.may_look_at(object, player)
            }
            // Rule 402.3; 701.20a: a player who plays with their hand
            // revealed shows it to everyone.
            Zone::Hand(owner) => {
                owner == player
                    || self.player_has(owner, |st| match st {
                        crate::ability::StaticAbility::PlayWithHandRevealed => true,
                        crate::ability::StaticAbility::PlayWithCardsRevealed(cards) => {
                            crate::engine::targets::matches_ignoring_zone(
                                self,
                                cards,
                                object,
                                crate::engine::asker::Asker::new(owner, None),
                            )
                        }
                        _ => false,
                    })
            }
            // Rules 400.2 / 708.5 / 708.9: public, but a face-down spell or
            // permanent only to its controller, until the game ends, or to
            // a player an effect lets look at it.
            Zone::Battlefield | Zone::Stack => {
                !o.face_down
                    || o.controller == player
                    || self.is_finished()
                    || self.may_look_at(object, player)
            }
            // Rules 406.3 / 406.3b / 702.143c; 702.143f: foretold cards are
            // revealed at the end of the game.
            Zone::Exile => {
                !o.face_down
                    || (o.foretold_turn.is_some() && (o.owner == player || self.is_finished()))
                    || self
                        .play_permissions
                        .iter()
                        .any(|p| p.card == object && p.player == player)
                    // Rule 702.75a: the controller of the permanent that
                    // exiled it with hideaway.
                    || (o.hidden_away
                        && self
                            .permanents()
                            .any(|p| p.controller == player && p.exiled_with.contains(&object)))
                    // Rules 406.3 / 406.3a: a static ability letting them
                    // look at it ("you may look at cards exiled with this").
                    || self.may_look_at(object, player)
            }
            Zone::Graveyard(_) | Zone::Command => true,
            // Rules 702.26b-d: a phased-out permanent is still on the
            // battlefield, public as it is there.
            Zone::PhasedOut => !o.face_down || o.controller == player || self.is_finished(),
            // Rule 400.11a: a card outside the game, being played, is its
            // owner's to see (it's public once on the stack or battlefield).
            // Rule 707.13: a copy of a card named to everyone.
            Zone::Outside(owner) => owner == player || o.is_copy || self.is_finished(),
        }
    }

    /// Whether `player` knows which card `object` is: they may see it
    /// (`visible_to`), or it's a library card they looked at, saw revealed
    /// or saw put there, and it has stayed there unshuffled since
    /// (`GameObject::known_to`; see the module doc). Not a rule: the
    /// engine never plays from it; `view_for` shows these cards.
    pub fn knows(&self, object: ObjectId, player: PlayerId) -> bool {
        self.visible_to(object, player)
            || self
                .object(object)
                .is_some_and(|o| o.known_to.contains(&player))
    }

    /// The game as `player` may see it, for a client: every object they
    /// don't know (`knows`: they can't see it, `visible_to`, and it isn't
    /// a library card they remember) keeps its place, zone, status and counters
    /// but its card becomes a placeholder with no identity
    /// (`CardDefinition::unknown`), so zone sizes and order stay known
    /// (401.3, 402.3) and nothing identifies the card. A face-down spell or
    /// permanent they can't see keeps what makes it face down, so its
    /// characteristics are still the face-down ones (708.2: a 2/2 creature
    /// with no name, plus ward {2} for disguise and cloak). Other players'
    /// cards outside the game (their sideboards, 400.11a) become
    /// placeholders too, and so does the last known information of a
    /// face-down spell, permanent or exiled card they couldn't see, and the
    /// history's
    /// record of what an object they can't see was before it moved
    /// (`hide_history`). The engine never
    /// reads this view: actions are applied to the whole state.
    pub fn view_for(&self, player: PlayerId) -> GameState {
        let _layers = self.layer_session();
        // Rule 724.4: their own view and that of a player they control.
        let theirs: Vec<PlayerId> = self
            .players_controlled_by(player)
            .into_iter()
            .chain([player])
            .collect();
        let mut view = self.clone();
        let hidden: Vec<ObjectId> = self
            .objects
            .keys()
            .copied()
            .filter(|id| !self.knows(*id, player))
            .collect();
        let unknown = Arc::new(CardDefinition::unknown());
        for &id in &hidden {
            let Some(o) = view.object_mut(id) else {
                continue;
            };
            match o.zone {
                // Rule 402.3: only how many cards there are, and who they
                // were shown to.
                Zone::Hand(owner) => {
                    let (since, revealed) = (o.zone_entered_turn, std::mem::take(&mut o.revealed));
                    view.insert_object(id, unknown.clone(), owner, Zone::Hand(owner));
                    let o = view.object_mut(id).expect("just put there");
                    (o.zone_entered_turn, o.timestamp) = (since, 0);
                    o.revealed = revealed;
                }
                _ => hide(o, &unknown),
            }
        }
        // Rule 708.5: nor what's face down in a merged permanent.
        for o in self.objects.values().filter(|o| o.merged.is_some()) {
            if !self.may_look_under(o, player)
                && let Some(merged) = view.object_mut(o.id).and_then(|o| o.merged.as_mut())
            {
                merged.hide_face_down(&unknown);
            }
        }
        self.hide_history(&mut view.history, &theirs, &hidden, &unknown);
        // The last known information of a permanent that left the
        // battlefield is kept under its new id too (608.2h); for a new
        // object the viewer can't see, it would tell what it is.
        for id in &hidden {
            if let Some(o) = view.last_known.unnoted_mut().get_mut(id) {
                hide(o, &unknown);
            }
        }
        let finished = self.is_finished();
        for o in view
            .last_known
            .unnoted_mut()
            .values_mut()
            .chain(view.last_known_off_battlefield.unnoted_mut().values_mut())
        {
            let seen = match o.zone {
                // Rule 406.3: only by whoever saw it while it was there
                // (`seen_face_down_in_exile`); 702.143f: a foretold card is
                // revealed at the end of the game.
                Zone::Exile => {
                    o.revealed
                        .iter()
                        .any(|r| r.to.is_none_or(|p| theirs.contains(&p)))
                        || (o.foretold_turn.is_some() && finished)
                }
                // Rules 708.5 / 708.9.
                _ => theirs.contains(&o.controller) || finished,
            };
            if o.face_down && !seen {
                hide(o, &unknown);
            }
            // Rule 402.3: a card that has left another player's hand, unless
            // it was shown to the viewer there (701.20a, 701.20e).
            if let Zone::Hand(owner) = o.zone
                && !theirs.contains(&owner)
                && !o
                    .revealed
                    .iter()
                    .any(|r| r.to.is_none_or(|p| theirs.contains(&p)))
            {
                hide(o, &unknown);
            }
        }
        // Rule 724.4: a controlled player's too.
        for p in &mut view.players {
            if p.id != player {
                for card in &mut p.sideboard {
                    *card = CardDefinition::unknown();
                }
            }
        }
        // Rules 607.2d / 608.2d: a secret choice is seen by its chooser
        // only, until it's revealed (701.20a).
        let hidden_from = |by: Option<PlayerId>| by.is_some_and(|by| !theirs.contains(&by));
        let secret = |o: &crate::object::GameObject| {
            hidden_from(o.chosen_secretly_by) || hidden_from(o.player_chosen_secretly_by)
        };
        let hide_choices = |o: &mut crate::object::GameObject| {
            if hidden_from(o.chosen_secretly_by) {
                o.chosen_creature_type = None;
            }
            if hidden_from(o.player_chosen_secretly_by) {
                o.chosen_player = None;
            }
        };
        let secret_ids: Vec<ObjectId> = view
            .objects
            .iter()
            .filter(|(_, o)| secret(o))
            .map(|(id, _)| *id)
            .collect();
        for id in secret_ids {
            if let Some(o) = view.object_mut(id) {
                hide_choices(o);
            }
        }
        // Rule 607.5a: nor one a permanent set aside to be a copy.
        for e in view.continuous_effects.iter_mut() {
            if let crate::state::ContinuousEffectKind::CopyEnds { choices, .. } = &mut e.kind
                && choices.secretly_by.is_some_and(|by| !theirs.contains(&by))
            {
                choices.creature_type = None;
            }
        }
        for o in view
            .last_known
            .unnoted_mut()
            .values_mut()
            .chain(view.last_known_off_battlefield.unnoted_mut().values_mut())
        {
            if secret(o) {
                hide_choices(o);
            }
        }
        if let Some(paused) = &mut view.paused_resolution
            && self.object(paused.ctx.source).is_some_and(secret)
        {
            paused.ctx.chosen_creature_type = None;
        }
        // Rule 101.4a: a card chosen from a hidden zone stays face down
        // while the other players choose: not which card it is, nor which
        // of the cards the viewer may remember (from an earlier look).
        if let Some(paused) = &mut view.paused_resolution {
            paused.ctx.last_chosen.retain(|id| !hidden.contains(id));
            // Rule 608.2d: a number another player chose secretly, until
            // it's revealed.
            paused
                .ctx
                .secret_numbers
                .retain(|n| n.revealed || theirs.contains(&n.player));
            // Rule 701.38: nor a secret vote.
            paused
                .ctx
                .votes
                .retain(|v| !v.secret || theirs.contains(&v.chosen_by));
        }
        // It holds the whole state the action was taken in.
        view.under_way = None;
        // Rule 401.2: a library's order, for a card that might stay there.
        for e in &mut view.entering {
            e.zone_was.clear();
        }
        // What it draws next would tell the order of every shuffle to come.
        view.rng = crate::rng::Rng::new(0);
        hide_names(&mut view.log, player);
        self.hide_library_order(&mut view, player, &hidden);
        // The card table would list every card of each deck: the view's
        // has what the cards the viewer sees can bring in.
        let table = std::mem::take(&mut view.card_table);
        view.complete_card_table(&table);
        view
    }
}

/// Where the numbers standing for unknown library cards in a view start:
/// no object of a game is numbered that high.
const UNKNOWN_IN_LIBRARY: u32 = 0x8000_0000;

impl GameState {
    /// Rule 701.24a: nobody knows where a card is in a library once it's
    /// shuffled, but it keeps its id there, so a viewer who saw that id
    /// before could find it again. In `view` each library card of `hidden`
    /// gets a number that only says how far it is from the bottom, in the
    /// library and in the pending decision, and nothing else of it is left.
    /// Rules 401.2 / 402.3: a decision another player makes doesn't tell
    /// the viewer which cards they can't see are among its answers, nor how
    /// many.
    fn hide_library_order(&self, view: &mut GameState, viewer: PlayerId, hidden: &[ObjectId]) {
        let unknown = Arc::new(CardDefinition::unknown());
        let mut hidden: HashSet<ObjectId> = hidden.iter().copied().collect();
        let answering = self
            .pending
            .as_ref()
            .is_some_and(|d| self.sees_for(viewer, d.player()));
        // What the viewer may answer with keeps the id the answer names.
        if answering && let Some(decision) = &mut view.pending {
            asked_about(decision, &mut |asked| {
                if let AskedAbout::Answers(ids) = asked {
                    for id in ids {
                        hidden.remove(id);
                    }
                }
            });
        }
        let mut numbers: HashMap<ObjectId, ObjectId> = HashMap::new();
        for p in &self.players {
            let owner = p.id;
            for (from_bottom, id) in p.library.iter().rev().enumerate() {
                if !hidden.contains(id) {
                    continue;
                }
                let number = UNKNOWN_IN_LIBRARY + ((owner.0 as u32) << 24) + from_bottom as u32;
                let number = ObjectId(number);
                numbers.insert(*id, number);
                view.objects.remove(id);
                view.last_known.remove(id);
                view.last_known_off_battlefield.remove(id);
                view.insert_object(number, unknown.clone(), owner, Zone::Library(owner));
            }
        }
        view.next_timestamp = self.next_timestamp;
        let renumber = |ids: &mut Vec<ObjectId>| {
            for id in ids {
                *id = numbers.get(id).copied().unwrap_or(*id);
            }
        };
        for p in &mut view.players {
            renumber(&mut p.library);
        }
        view.arrivals.retain(|a| !hidden.contains(&a.now));
        if let Some(paused) = &mut view.paused_resolution {
            let ctx = &mut paused.ctx;
            for ids in [
                &mut ctx.last_moved,
                &mut ctx.tracked,
                &mut ctx.last_put_on,
                &mut ctx.last_revealed,
            ] {
                renumber(ids);
            }
            ctx.this_found = ctx.this_found.filter(|id| !numbers.contains_key(id));
        }
        let Some(decision) = &mut view.pending else {
            return;
        };
        // Rule 702.94a: that it has miracle, and for what cost, is the
        // drawn card's to know.
        if let Decision::Miracle { player, card, .. } = decision
            && hidden.contains(card)
        {
            *decision = Decision::RevealDrawn {
                player: *player,
                card: *card,
                source: *card,
            };
        }
        asked_about(decision, &mut |asked| match asked {
            AskedAbout::Answers(ids) if !answering => ids.retain(|id| !hidden.contains(id)),
            AskedAbout::Outside(places) => {
                if !answering {
                    places.clear();
                }
            }
            AskedAbout::Answers(ids) | AskedAbout::Shown(ids) => renumber(ids),
            AskedAbout::Card(id) => *id = numbers.get(id).copied().unwrap_or(*id),
            AskedAbout::Named(ids, names) => {
                for (id, name) in ids.iter().zip(names) {
                    if hidden.contains(id) {
                        name.clone_from(&unknown.name);
                    }
                }
                renumber(ids);
            }
        });
    }
}

/// The cards a decision holds that a player may not see.
enum AskedAbout<'a> {
    /// The legal answers.
    Answers(&'a mut Vec<ObjectId>),
    /// Cards shown with it, however many everyone knows.
    Shown(&'a mut Vec<ObjectId>),
    /// Cards shown with it, and their names.
    Named(&'a mut Vec<ObjectId>, &'a mut Vec<String>),
    /// The cards outside the game (400.11a) among the legal answers, by
    /// their places there.
    Outside(&'a mut Vec<usize>),
    /// The card it's about.
    Card(&'a mut ObjectId),
}

/// Shows `visit` the cards `decision` holds that may be in a hidden zone.
fn asked_about(decision: &mut Decision, visit: &mut dyn FnMut(AskedAbout)) {
    use AskedAbout::{Answers, Card, Named, Outside, Shown};
    use Decision as D;
    use EffectChoice as C;
    match decision {
        D::EnterChoice { looked, .. } => visit(Shown(looked)),
        D::EnterAsCopy { candidates, .. }
        | D::EnterChooseObject { candidates, .. }
        | D::EnterExiling { candidates, .. }
        | D::EnterSacrificing { candidates, .. }
        | D::EnterRevealing { candidates, .. }
        | D::EnterOnlyIf { candidates, .. }
        | D::ChooseEnchanted { candidates, .. } => visit(Answers(candidates)),
        D::OpeningHand {
            candidates,
            exiling_for,
            ..
        } => {
            visit(Answers(candidates));
            exiling_for.retain_mut(|(card, _)| {
                let mut one = vec![*card];
                visit(Answers(&mut one));
                !one.is_empty()
            });
        }
        D::Miracle { card, .. } | D::RevealDrawn { card, .. } => visit(Card(card)),
        D::OrderLibraryCards { cards, names, .. } | D::OrderGraveyardCards { cards, names, .. } => {
            visit(Named(cards, names))
        }
        D::EffectChoice { choice, .. } | D::ReplacementEffectChoice { choice, .. } => {
            match choice {
                C::DiscardToLibrary { discarded, .. } => visit(Shown(discarded)),
                C::SacrificeOrDiscard { candidates, .. }
                | C::Behold { candidates, .. }
                | C::GrantPlay { candidates, .. }
                | C::ChooseObjects { candidates, .. } => visit(Answers(candidates)),
                C::ChooseCards {
                    candidates, looked, ..
                } => {
                    visit(Answers(candidates));
                    visit(Shown(looked));
                }
                C::TopOrBottom { card, .. } | C::MutateOver { card, .. } => visit(Card(card)),
                C::CastIfAble { card, or, .. } => {
                    visit(Card(card));
                    visit(Answers(or));
                }
                C::CastAnyOf { cards, lands, .. } => {
                    visit(Answers(cards));
                    visit(Answers(lands));
                }
                C::SeparatePiles { cards, made, .. } => {
                    visit(Shown(cards));
                    made.iter_mut().for_each(|pile| visit(Shown(pile)));
                }
                C::ChoosePile { piles, .. } => piles.iter_mut().for_each(|pile| visit(Shown(pile))),
                C::Scry { looked } | C::Fateseal { looked } | C::Surveil { looked } => {
                    visit(Shown(looked))
                }
                C::OrderCards { cards, .. }
                | C::ArrangeGraveyard { cards }
                | C::LibraryPositions { cards, .. } => visit(Shown(cards)),
                C::FromOutsideGame { candidates, .. }
                | C::RevealFromOutsideGame { candidates, .. } => visit(Outside(candidates)),
                C::SearchWithOutsideGame {
                    library,
                    outside,
                    found,
                    ..
                } => {
                    visit(Answers(library));
                    visit(Outside(outside));
                    found_cards(found, visit);
                }
                C::ChooseFoundCards { found, picked, .. } => {
                    found_cards(found, visit);
                    found_cards(picked, visit);
                }
                _ => {}
            }
        }
        _ => {}
    }
}

/// `asked_about` for the cards found in a library.
fn found_cards(found: &mut [FoundCard], visit: &mut dyn FnMut(AskedAbout)) {
    for card in found {
        if let FoundCard::Library(id) = card {
            visit(AskedAbout::Card(id));
        }
    }
}

impl GameState {
    /// Rules 401.2 / 406.3 / 708.2: the turn's events name objects by the id
    /// they have after the event, and some carry what the object was (its last
    /// known information, or how it entered, was cast, or dealt damage). For an
    /// object the viewer can't see now, that would tell them what it is: a
    /// permanent exiled face down traced back to the creature it was, a card
    /// shuffled into a library found again. Those records become the
    /// placeholder; the rest of each event (which zones, which players) stays.
    /// So do those of a card that moved between hidden zones and has moved on
    /// since (400.7: nothing says now who saw it), unless it was in the
    /// viewer's hand (`theirs`: the players they see for). And of one put into
    /// a hidden zone from elsewhere, until what it became is seen: that it's
    /// named again would say that this is the card drawn or put away.
    fn hide_history(
        &self,
        history: &mut crate::event::History,
        theirs: &[PlayerId],
        hidden: &[ObjectId],
        unknown: &Arc<CardDefinition>,
    ) {
        use crate::event::{GameEvent as E, LastKnown};
        let hidden: HashSet<ObjectId> = hidden.iter().copied().collect();
        let scrub = |lk: &mut Arc<LastKnown>| {
            *lk = Arc::new(LastKnown {
                card: unknown.clone(),
                ..(**lk).clone()
            });
        };
        let unseen = |zone: &Zone| matches!(zone, Zone::Hand(_) | Zone::Library(_));
        // What an object that's gone became, if the viewer sees it.
        let seen_since = |was: ObjectId| {
            let mut now = self.objects.values();
            now.any(|o| o.came_from(was) && !hidden.contains(&o.id))
        };
        let hide_events = |events: &mut [E]| {
            for e in events {
                match e {
                    E::ZoneChange {
                        object,
                        from,
                        to,
                        player,
                        last_known: Some(lk),
                        ..
                    } if self.object(*object).is_none()
                        && match unseen(from) {
                            true => unseen(to) || *to == Zone::Exile,
                            false => unseen(to) && !seen_since(*object),
                        }
                        && !(theirs.contains(player)
                            && (matches!(from, Zone::Hand(_)) || matches!(to, Zone::Hand(_)))) =>
                    {
                        scrub(lk)
                    }
                    E::ZoneChange {
                        object,
                        last_known: Some(lk),
                        ..
                    }
                    | E::Entered {
                        object,
                        as_entered: Some(lk),
                        ..
                    }
                    | E::Sacrificed {
                        object,
                        last_known: lk,
                        ..
                    }
                    | E::Destroyed {
                        object,
                        last_known: lk,
                        ..
                    }
                    | E::SpellCast {
                        spell: object,
                        cast: lk,
                        ..
                    }
                    | E::DamageDealt {
                        source: object,
                        source_as_dealt: Some(lk),
                        ..
                    } if hidden.contains(object) => scrub(lk),
                    _ => {}
                }
            }
        };
        hide_events(history.this_turn.events_mut());
        hide_events(&mut Arc::make_mut(&mut history.last_turn)[..]);
        for (_, events) in history
            .last_turn_of
            .iter_mut()
            .chain(history.since_turn_of.iter_mut())
            .chain(history.last_combat_of.iter_mut())
        {
            hide_events(&mut Arc::make_mut(events)[..]);
        }
    }
}

/// Replaces what identifies `o` with the placeholder, and forgets the
/// object it was before its last zone change (rules 406.3, 708.5: a card
/// exiled or put onto the battlefield face down from a public zone would
/// otherwise be traced back to the face-up object it was).
fn hide(o: &mut crate::object::GameObject, unknown: &Arc<CardDefinition>) {
    o.previous_id = None;
    o.card = unknown.clone();
    o.original_card = None;
    // Rule 731.2e: a merged permanent's face-up components are seen.
    let seen = |m: &crate::mechanics::merge::MergedPermanent| m.has_face_up();
    match o.merged.as_mut().filter(|m| seen(m)) {
        Some(merged) => merged.hide_face_down(unknown),
        None => o.merged = None,
    }
    o.melded = vec![];
    o.chosen_copy_values = None;
    o.copiable_as_it_left = None;
    // Rule 702.143b: another of the card's words.
    o.foretell_cost = None;
}

thread_local!(static UNCHECKED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

/// Does `play` without checking each action for leaks ([`check`]), which
/// takes many times longer than the action: for a test that plays every
/// card, or tries the same moves again and again.
pub fn unchecked<T>(play: impl FnOnce() -> T) -> T {
    // Put back even if `play` panics, as a sweep goes on to the next card.
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            UNCHECKED.set(self.0);
        }
    }
    let _restore = Restore(UNCHECKED.replace(true));
    play()
}

/// Checked after every action in debug builds, so by every test that isn't
/// [`unchecked`]: what each player is sent of the state `after` it
/// identifies no card hidden from them ([`named`]) and depends on none
/// ([`differs`]).
#[cfg(debug_assertions)]
pub(crate) fn check(before: &GameState, after: &GameState) {
    if UNCHECKED.get() {
        return;
    }
    // The queries it asks try actions themselves, whose costs aren't the
    // action's (`mana_taken`).
    let (leak, _) = crate::queries::mana_taken(|| unchecked(|| leak(before, after)));
    if let Some((viewer, leak)) = leak {
        panic!("{viewer:?} is sent what they can't see: {leak}");
    }
}

/// The first player sent something they can't see, and what.
#[cfg(debug_assertions)]
fn leak(before: &GameState, after: &GameState) -> Option<(PlayerId, String)> {
    let _layers = after.layer_session();
    // Rules 601.2c / 602.2a / 603.3: what a spell or ability targets, and
    // what an ability is of, is announced, wherever that card is now.
    let announced: HashSet<ObjectId> = (after.stack.iter())
        .flat_map(|e| {
            let source = match &e.source {
                crate::stack::StackSource::Ability { source, .. } => Some(*source),
                crate::stack::StackSource::Spell(_) => None,
            };
            let targets = e.targets.iter().filter_map(|t| match t {
                crate::target::Target::Object(id) => Some(*id),
                _ => None,
            });
            source.into_iter().chain(targets).collect::<Vec<_>>()
        })
        .chain(after.delayed_triggers.iter().map(|d| d.source))
        .chain(after.paused_resolution.iter().map(|p| p.ctx.source))
        .collect();
    for viewer in after.players_in_game() {
        let hidden: Vec<ObjectId> = after
            .objects
            .values()
            .filter(|o| !o.card.unknown && !after.knows(o.id, viewer))
            .filter(|o| !announced.contains(&o.id))
            .map(|o| o.id)
            .collect();
        if hidden.is_empty() {
            continue;
        }
        let sent = serde_json::to_value(after.view_for(viewer)).expect("a state serializes");
        let leak = named(before, after, viewer, &hidden, &sent)
            .or_else(|| differs(after, viewer, &hidden, &sent));
        if let Some(leak) = leak {
            return Some((viewer, leak));
        }
    }
    None
}

/// A part of the view `sent` to `viewer` that identifies one of the
/// `hidden` cards, unless they could tell it before the action or the log
/// just named it to them.
#[cfg(debug_assertions)]
fn named(
    before: &GameState,
    after: &GameState,
    viewer: PlayerId,
    hidden: &[ObjectId],
    sent: &serde_json::Value,
) -> Option<String> {
    let told =
        |text: &str, words: &[&str]| words.iter().any(|w| text.contains(&format!("\"{w}\"")));
    // A card, or what one is called: not a name chosen, nor a subtype.
    let told_as_card = |text: &str, words: &[&str]| {
        ["name", "source_name", "oracle_id"].iter().any(|key| {
            words
                .iter()
                .any(|w| text.contains(&format!("\"{key}\":\"{w}\"")))
        })
    };
    let known: HashSet<&str> = after
        .objects
        .values()
        .filter(|o| !hidden.contains(&o.id))
        .map(|o| o.card.name.as_str())
        .collect();
    let fields: Vec<(&String, String)> = sent
        .as_object()?
        .iter()
        .map(|(field, value)| (field, value.to_string()))
        .collect();
    // The cards known to them, and those they can bring in; and the log.
    let (told_openly, rest): (Vec<_>, Vec<_>) = fields
        .iter()
        .partition(|(field, _)| matches!(field.as_str(), "card_table" | "log"));
    let mut before_it: Option<String> = None;
    for id in hidden {
        let card = &after.object(*id)?.card;
        if card.name.is_empty() || known.contains(card.name.as_str()) {
            continue;
        }
        let id = card.oracle_id.as_ref().map_or("", |id| id.as_str());
        let words = [card.name.as_str(), id];
        if told_openly.iter().any(|(_, text)| told(text, &words)) {
            continue;
        }
        let Some((field, _)) = rest.iter().find(|(_, text)| told_as_card(text, &words)) else {
            continue;
        };
        let before_it = before_it.get_or_insert_with(|| {
            serde_json::to_string(&before.view_for(viewer)).expect("a state serializes")
        });
        if !told(before_it, &words) {
            return Some(format!("{} in `{field}`", card.name));
        }
    }
    None
}

/// Something `viewer` is sent (their view, `sent`, or a query's answer)
/// that is different in a game that differs from `s` only in what's hidden
/// from them: which card each of the `hidden` ones is, and what's random.
#[cfg(debug_assertions)]
fn differs(
    s: &GameState,
    viewer: PlayerId,
    hidden: &[ObjectId],
    sent: &serde_json::Value,
) -> Option<String> {
    let mut other = s.clone();
    other.rng = crate::rng::Rng::new(!viewer.0 as u64);
    for owner in s.players_in_game() {
        let theirs: Vec<ObjectId> = hidden
            .iter()
            .copied()
            .filter(|id| s.object(*id).is_some_and(|o| o.owner == owner))
            .collect();
        for (i, id) in theirs.iter().enumerate() {
            let next = s.object(theirs[(i + 1) % theirs.len()])?.card.clone();
            other.object_mut(*id)?.card = next;
        }
    }
    let _layers = other.layer_session();
    // An effect may show some cards and not others (`PlayWithCardsRevealed`).
    if s.objects
        .keys()
        .any(|id| s.knows(*id, viewer) != other.knows(*id, viewer))
    {
        return None;
    }
    let view = serde_json::to_value(other.view_for(viewer)).expect("a state serializes");
    if view != *sent {
        let (a, b) = (sent.as_object()?, view.as_object()?);
        let field = a.iter().find(|(k, v)| b.get(*k) != Some(v));
        return Some(format!("the view's {:?} depends on hidden cards", field?.0));
    }
    let answers = [answers(s, viewer), answers(&other, viewer)];
    let at = answers[0].iter().zip(&answers[1]).find(|(a, b)| a != b);
    at.map(|(a, b)| format!("a query's answer depends on hidden cards: {a} / {b}"))
}

/// What the queries a client asks for `viewer` answer, from the whole state.
#[cfg(debug_assertions)]
fn answers(s: &GameState, viewer: PlayerId) -> Vec<String> {
    use crate::queries as q;
    let you = Some(viewer);
    let mut out = vec![
        format!("{:?}", q::request_for(s, you)),
        format!("{:?}", q::pending_description_for(s, you)),
        format!("{:?}", q::stack_view(s, you)),
        format!("{:?}", q::effects_view(s, you)),
        format!("{:?}", q::turn_view_for(s, you)),
        format!("{:?}", q::acting(s)),
        format!("{:?}", q::board_view_for(s, you)),
    ];
    if s.decides_for(viewer) == viewer {
        out.extend([
            format!("{:?}", q::playable_cards(s, viewer)),
            format!("{:?}", q::mana_sources(s, viewer)),
            format!("{:?}", q::attack_options(s, viewer)),
            format!("{:?}", q::special_actions(s, viewer)),
            format!("{:?}", q::offered_elsewhere(s, viewer)),
        ]);
    }
    out
}
