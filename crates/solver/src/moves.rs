//! Move generation: every legal action of the player (player 0) in a
//! state, with every choice it carries, up to the equivalences documented
//! in `payments` — built from the engine's queries (`playable_cards`,
//! `cast_info`, `abilities_for`, `can_activate`, `target_options`,
//! `cost_choices`, `mana_sources`, `attack_options`, `choice_order`, ...)
//! and checked with `apply`. What a client offers is what's
//! enumerated: casts of the cards `playable_cards` lists (in every way
//! `cast_info` describes), activations `can_activate` allows, the special
//! actions the queries list, and every answer to a pending decision.
//!
//! Anything it can't enumerate is recorded in `Gaps` (the result is then
//! not a proof).

use mtg_engine_core::action::{
    AdditionalCost, AlternativeCost, AttackDeclaration, DamageAssignment, EnlistDeclaration,
    ManaSource, Payment,
};
use mtg_engine_core::card::SplitHalf;
use mtg_engine_core::lookups::Kinds;
use mtg_engine_core::queries::{
    self, AbilityKind, Asked, CastInfo, CastingCost, DivisionAnswer, Least, Reach, TargetQuery,
    abilities_for, activation_action, attack_options, can_activate, cast_info_alone, mana_sources,
    without_words,
};
use mtg_engine_core::state::Decision;
use mtg_engine_core::target::Target;
use mtg_engine_core::zone::Zone;
use mtg_engine_core::{GameAction, GameState, ObjectId, PlayerId};

use crate::play::apply;

use crate::canon::Key;
use crate::costs;
use crate::gaps::{Gaps, permutations_capped, product, subsets, subsets_capped};
use crate::payments::{Attempt, Read, Sources, payment_mut, payments, unaided};
use crate::play::{YOU, flags};
use crate::targets::target_vectors;

/// A candidate move: the action, and the state `apply` returned for it
/// when the generator already tried it (before the opponent's answers).
#[derive(Clone, Debug)]
pub struct Move {
    pub action: GameAction,
    pub applied: Option<GameState>,
    /// An activation that costs nothing (no mana, no other cost: Dark Maze's
    /// "{0}: ..."), so it can be repeated without end.
    pub free: bool,
}

impl Move {
    pub fn pass() -> Move {
        Move::untried(GameAction::pass(YOU))
    }
    fn untried(action: GameAction) -> Move {
        Move {
            action,
            applied: None,
            free: false,
        }
    }
}

/// The largest X tried beyond what the player's mana could pay.
const X_SLACK: u32 = 2;

/// What move generation knows about the whole puzzle.
#[derive(Clone, Debug)]
pub struct Context {
    /// Whose moves they are: the solver's, player 0. Another's have no mana
    /// abilities on their own (`moves_with`).
    pub you: PlayerId,
    /// One way to pay the mana of each cast and activation, the engine's
    /// own choice (`queries::auto_payment`), stands for them all.
    pub one_payment: bool,
    /// A card in the game asks for a tapped permanent (a filter with
    /// `Predicate::Tapped` not under `Not`): mana abilities are offered on
    /// their own everywhere (see `Gen::floats`).
    pub full_floats: bool,
    /// What the transposition table's keys may leave out (`canon`): the
    /// types and sources of mana spent, when no card reads them
    /// ([`reads_mana_spent`]).
    pub canon: crate::canon::Canon,
    /// The kinds of event of this turn that something looked up: moves that
    /// differ only in events of others are one.
    pub events: Kinds,
}

impl Default for Context {
    fn default() -> Context {
        Context {
            you: YOU,
            one_payment: false,
            full_floats: false,
            canon: Default::default(),
            events: Kinds::default(),
        }
    }
}

impl Context {
    /// The context of a puzzle starting at `s`.
    pub fn of(s: &GameState) -> Context {
        let mut full_floats = false;
        let mut cards: Vec<&mtg_engine_core::CardDefinition> =
            s.objects.values().map(|o| &*o.card).collect();
        for p in &s.players {
            cards.extend(p.sideboard.iter());
        }
        // Every card the game can bring in (tokens, named cards, ...).
        let table: Vec<&mtg_engine_core::CardDefinition> =
            s.card_table.iter().map(|(_, c)| &**c).collect();
        let canon = crate::canon::Canon {
            mana_spent_lengths: !cards
                .iter()
                .chain(table.iter())
                .any(|c| reads_mana_spent(c)),
        };
        for c in cards {
            let v = serde_json::to_value(c).unwrap_or_default();
            if asks_for_tapped(&v, false) {
                full_floats = true;
                break;
            }
        }
        Context {
            full_floats,
            canon,
            ..Default::default()
        }
    }

    /// What may be read later of how mana was made and spent.
    fn read(&self) -> Read {
        Read {
            types: !self.canon.mana_spent_lengths,
            events: self.events,
        }
    }
}

/// The quantities and effects that read the types or sources of mana
/// spent (not only how much): a card naming none of them can't tell two
/// payments of a generic cost apart (`canon::Canon::mana_spent_lengths`).
const MANA_SPENT_READERS: [&str; 9] = [
    "ColorsOfManaSpentToCast",
    "ManaOfTypeSpentToCast",
    "ManaFromSourcesSpentToCast",
    "ManaSpentFrom",
    "SpentOnX",
    "SnowManaOfItsColorsSpentToCast",
    "ManaSpentToActivate",
    "EventManaSpent",
    "NoteManaSpent",
];

/// How a card's JSON says that only mana from some sources may be spent.
const MANA_FROM: [&str; 3] = [
    "\"SpendOnlyManaFrom\"",
    "\"spend_only_mana_from\":{",
    "\"mana_from\":{",
];

/// Whether `card` reads the types or sources of mana spent, or that may be.
pub fn reads_mana_spent(card: &mtg_engine_core::CardDefinition) -> bool {
    let text = serde_json::to_string(card).unwrap_or_default();
    let mut readers = MANA_SPENT_READERS.iter().chain(&MANA_FROM);
    readers.any(|r| text.contains(r))
}

/// Whether a card's definition (as JSON) has the `Tapped` predicate other
/// than under `Not` ("untapped").
fn asks_for_tapped(v: &serde_json::Value, negated: bool) -> bool {
    match v {
        serde_json::Value::String(t) => t == "Tapped" && !negated,
        serde_json::Value::Array(a) => a.iter().any(|x| asks_for_tapped(x, negated)),
        serde_json::Value::Object(m) => m.iter().any(|(k, x)| {
            if k == "Tapped" {
                return !negated;
            }
            asks_for_tapped(x, negated || k == "Not")
        }),
        _ => false,
    }
}

/// Whether the mana ability activation that led from `s` (keyed `s_key`)
/// to `after` only tapped `source` and added mana (history and log aside),
/// with the board unchanged and nothing triggered.
fn pure_float(s: &GameState, as_it_is: &AsItIs, after: &GameState, source: ObjectId) -> bool {
    if after.stack != s.stack || after.pending.is_some() || !after.pending_triggers.is_empty() {
        return false;
    }
    let mut back = after.clone();
    match (back.object_mut(source), s.object(source)) {
        (Some(o), Some(was)) => o.tapped = was.tapped,
        _ => return false,
    }
    back.players[YOU.0 as usize].mana_pool = s.player(YOU).mana_pool.clone();
    back.history = s.history.clone();
    // Words only (`canon::key` leaves them out too).
    back.log = s.log.clone();
    (back == *s || crate::canon::key(&back) == as_it_is.key(s))
        && queries::board_view(after) == *as_it_is.board(s)
}

/// Whether the turn's history is `s`'s in all three after different events:
/// floating's in `after`, resolving's in `first`, and floating's then
/// resolving's in `both`.
fn floated_then_resolved(
    s: &GameState,
    after: &GameState,
    first: &GameState,
    both: &GameState,
) -> bool {
    let [s, after, first, both] = [s, after, first, both].map(|x| x.history.this_turn.unnoted());
    let Some(float) = after.strip_prefix(s) else {
        return false;
    };
    let Some(resolve) = first.strip_prefix(s) else {
        return false;
    };
    both.strip_prefix(s)
        .and_then(|x| x.strip_prefix(float))
        .is_some_and(|x| x == resolve)
}

/// `b` with what floating mana from `source` changes put back as in `a`:
/// there, and in the state an action under way happens again from.
fn unfloated(b: &GameState, a: &GameState, source: ObjectId) -> Option<GameState> {
    let you = YOU.0 as usize;
    let mut back = b.clone();
    back.object_mut(source)?.tapped = a.object(source)?.tapped;
    back.players[you].mana_pool = a.players[you].mana_pool.clone();
    back.history = a.history.clone();
    if let (Some(x), Some(y)) = (&mut back.under_way, &a.under_way)
        && let (Some(from), Some(as_in)) = (&mut x.from, &y.from)
    {
        **from = unfloated(from, as_in, source)?;
    }
    Some(back)
}

/// Whether floating mana with `float` (leading to `after`) and then
/// passing priority (the top of the stack resolves) ends where passing
/// and then floating does, but for the order of the two in the turn's
/// history: a window of events (`event::Window`) begins at a turn, a phase or
/// a step, never between two events of one step.
fn commutes_with_pass(
    s: &GameState,
    float: &GameAction,
    after: &GameState,
    source: ObjectId,
    passed: &mut Option<Option<GameState>>,
) -> bool {
    let pass = GameAction::pass(YOU);
    // Passing from `s` (the pass move's own result, kept for it).
    let Some(first) = passed
        .get_or_insert_with(|| apply(s, pass.clone(), &flags()).ok())
        .clone()
        .and_then(|x| crate::play::settle(x).ok())
    else {
        return false;
    };
    let Some(both) = apply(after, pass, &flags())
        .ok()
        .and_then(|x| crate::play::settle(x).ok())
    else {
        return false;
    };
    if !floated_then_resolved(s, after, &first, &both) {
        return false;
    }
    let same =
        |a: &GameState, b: &GameState| a == b || crate::canon::key(a) == crate::canon::key(b);
    // Passing leads to choosing targets for a triggered ability (603.3d),
    // when no mana can be floated: it can be as soon as they're chosen, the
    // same as before, if all that floating first changed is its source and
    // the pool, which that choice doesn't read (`Context::full_floats`
    // aside).
    if let Some(Decision::TriggerTargets {
        player: YOU,
        spell: None,
        ..
    }) = first.pending
    {
        let you = YOU.0 as usize;
        let tapped = |x: &GameState| x.object(source).map(|o| o.tapped);
        return first.players[you].mana_pool == s.players[you].mana_pool
            && both.players[you].mana_pool == after.players[you].mana_pool
            && tapped(&first) == tapped(s)
            && tapped(&both) == tapped(after)
            && unfloated(&both, &first, source).is_some_and(|x| same(&x, &first))
            && queries::board_view(&both) == queries::board_view(&first);
    }
    let Ok(second) = apply(&first, float.clone(), &flags()) else {
        return false;
    };
    let mut both = both;
    both.history = second.history.clone();
    // Words only (`canon::key` leaves them out too).
    both.log = second.log.clone();
    same(&both, &second)
}

fn payment_of(a: &GameAction) -> Option<&Payment> {
    match a {
        GameAction::CastSpell { payment, .. }
        | GameAction::ActivateAbility { payment, .. }
        | GameAction::Plot { payment, .. }
        | GameAction::Foretell { payment, .. }
        | GameAction::Suspend { payment, .. }
        | GameAction::TurnFaceUp { payment, .. }
        | GameAction::TakeSpecialAction { payment, .. }
        | GameAction::PutCompanionIntoHand { payment, .. }
        | GameAction::Unlock { payment, .. }
        | GameAction::DeclareAttackers { payment, .. }
        | GameAction::DeclareBlockers { payment, .. } => Some(payment),
        _ => None,
    }
}

/// Whether a cost entry names `id`.
fn names_object(c: &AdditionalCost, id: ObjectId) -> bool {
    use AdditionalCost as A;
    match c {
        A::Sacrifice(o)
        | A::Discard(o)
        | A::Reveal(o)
        | A::Behold(o)
        | A::Exile(o)
        | A::Casualty(o)
        | A::Return(o)
        | A::PutIntoGraveyard(o)
        | A::Unattach(o)
        | A::Blight(o)
        | A::Choose(o)
        | A::LifeForReduction(o)
        | A::Harmonize(o)
        | A::Emerge(o)
        | A::Offering(o)
        | A::Splice(o) => *o == id,
        A::Tap(v)
        | A::Convoke(v)
        | A::Delve(v)
        | A::Improvise(v)
        | A::Waterbend(v)
        | A::Teamwork(v)
        | A::Conspire(v)
        | A::CollectEvidence(v)
        | A::Untap(v) => v.contains(&id),
        A::RemoveCountersOfKind(v) => v.iter().any(|(o, _, _)| *o == id),
        A::ManaForCounters { source, .. } => *source == id,
        A::ManaCombination { .. }
        | A::TriggeredManaChoice { .. }
        | A::DeclineTriggeredMana { .. }
        | A::ManaAbilityX { .. }
        | A::OwnManaChoice { .. }
        | A::ManaAbilityPlayer { .. }
        | A::ManaAbilityChoice { .. }
        | A::Kicker { .. }
        | A::KickerAt(_)
        | A::FlashSurcharge
        | A::OwnFlash
        | A::Gift(_)
        | A::Assist(_)
        | A::PayLife
        | A::OptionalCost
        | A::CreatureType(_)
        | A::Offspring(_)
        | A::Replicate { .. }
        | A::Repeatable { .. }
        | A::Buyback
        | A::OneOf(_) => false,
    }
}

/// Every move of the player in `s`.
pub fn moves(s: &GameState, ctx: &Context, gaps: &mut Gaps) -> Vec<Move> {
    moves_with(s, ctx, gaps, true)
}

/// `moves`, with the mana abilities activated on their own that matter
/// (`Gen::floats`), or without any.
pub fn moves_with(s: &GameState, ctx: &Context, gaps: &mut Gaps, floats: bool) -> Vec<Move> {
    // Every query asks about `s`, which nothing changes meanwhile (`apply`
    // works on copies): one layer session for all of them, so they share
    // the characteristics worked out once, instead of each query opening
    // its own and comparing the state with the last one's.
    s.with_layers(|| moves_in(s, ctx, gaps, floats))
}

fn moves_in(s: &GameState, ctx: &Context, gaps: &mut Gaps, floats: bool) -> Vec<Move> {
    if let Some(d) = &s.pending {
        if d.player() != ctx.you {
            return vec![];
        }
        let _t = crate::prof::time(5);
        return decision_answers(s, ctx, gaps);
    }
    if s.priority != Some(ctx.you) {
        return vec![];
    }
    let mut out = vec![Move::untried(GameAction::pass(ctx.you))];
    let mut g = Gen::new(s, ctx, gaps);
    {
        let _t = crate::prof::time(0);
        g.lands();
    }
    {
        let _t = crate::prof::time(1);
        g.casts();
    }
    {
        let _t = crate::prof::time(2);
        g.activations();
    }
    if floats {
        let _t = crate::prof::time(3);
        g.floats(ctx);
    }
    {
        let _t = crate::prof::time(4);
        g.specials();
    }
    // The pass, if the floats already tried it.
    if let Some(Some(after)) = g.passed.take() {
        out[0].applied = Some(after);
    }
    out.extend(g.out);
    out
}

/// What floats are compared with (`pure_float`) of the state they're made
/// in, each worked out once, when needed.
#[derive(Default)]
struct AsItIs {
    key: std::cell::OnceCell<Key>,
    board: std::cell::OnceCell<std::collections::BTreeMap<u32, queries::PermanentView>>,
}

impl AsItIs {
    /// The state's canonical key.
    fn key(&self, s: &GameState) -> Key {
        *self.key.get_or_init(|| crate::canon::key(s))
    }
    /// Its battlefield, as the players see it.
    fn board(&self, s: &GameState) -> &std::collections::BTreeMap<u32, queries::PermanentView> {
        self.board.get_or_init(|| queries::board_view(s))
    }
}

struct Gen<'a> {
    s: &'a GameState,
    you: PlayerId,
    one_payment: bool,
    read: Read,
    gaps: &'a mut Gaps,
    out: Vec<Move>,
    mana: Option<u32>,
    sources: Option<std::rc::Rc<Sources>>,
    reach: Reach<'a>,
    as_it_is: AsItIs,
    /// `apply` of passing priority in `s`, once tried (`floats`): the pass
    /// move's result.
    passed: Option<Option<GameState>>,
}

impl<'a> Gen<'a> {
    fn new(s: &'a GameState, ctx: &Context, gaps: &'a mut Gaps) -> Self {
        Gen {
            s,
            you: ctx.you,
            one_payment: ctx.one_payment,
            read: ctx.read(),
            gaps,
            out: vec![],
            mana: None,
            sources: None,
            reach: Reach::new(s, ctx.you),
            as_it_is: AsItIs::default(),
            passed: None,
        }
    }

    /// The player's mana sources, in classes (computed once).
    fn sources(&mut self) -> std::rc::Rc<Sources> {
        if self.sources.is_none() {
            let _t = crate::prof::time(13);
            self.sources = Some(std::rc::Rc::new(Sources::of(
                self.s, self.you, self.read, self.gaps,
            )));
        }
        self.sources.clone().expect("set above")
    }

    /// Whether what takes this much at the least can't be done with the mana
    /// there is.
    fn beyond_reach(&mut self, least: Least) -> bool {
        let most = match least {
            Least::Mana(1..) => self.sources().most_mana(self.s, self.you),
            _ => None,
        };
        least.is_beyond(most.map(|most| most as u32))
    }

    /// Adds every payment of `action` (its other choices set).
    fn paid(&mut self, action: GameAction) {
        self.paid_at(action, None, None);
    }

    /// `paid`, with what's known of the cost of the spell it casts, whatever
    /// its targets, and what trying it `unaided` gave.
    fn paid_at(&mut self, action: GameAction, cost: Option<&CastingCost>, tried: Option<Attempt>) {
        if self.one_payment {
            let paid = queries::auto_payment(self.s, &action).ok();
            self.out.extend(paid.map(Move::untried));
            return;
        }
        let srcs = self.sources();
        for (a, after) in payments(self.s, &srcs, &action, cost, tried, self.gaps) {
            self.out.push(Move {
                action: a,
                applied: Some(after),
                free: false,
            });
        }
    }

    /// An upper bound on the mana the player can make now: the pool, and
    /// each mana ability's mana when activated on its own.
    fn mana_bound(&mut self) -> u32 {
        if let Some(m) = self.mana {
            return m;
        }
        let s = self.s;
        let pool = s.player(self.you).mana_pool.total();
        let mut total = pool;
        for src in mana_sources(s, self.you) {
            let fixed = (src.produces.len() as u32).max(src.combination);
            let probe = GameAction::activate(self.you, src.object, src.ability)
                .mana_choice(src.options.first().copied())
                .build();
            let measured = queries::auto_payment(s, &probe)
                .ok()
                .and_then(|a| apply(s, a, &flags()).ok())
                .map(|after| {
                    after
                        .player(self.you)
                        .mana_pool
                        .total()
                        .saturating_sub(pool)
                });
            total += measured.unwrap_or(fixed).max(fixed).max(1);
        }
        // Creatures and artifacts that can pay generic mana (convoke,
        // improvise, waterbend) and cards to delve.
        total += s.battlefield.len() as u32 + s.player(self.you).graveyard.len() as u32;
        self.mana = Some(total);
        total
    }

    fn lands(&mut self) {
        for p in queries::playable_lands(self.s, self.you).cards {
            match p.permissions {
                None => self.out.push(Move::untried(p.action)),
                Some(by) => self
                    .out
                    .extend(by.options.into_iter().map(|o| Move::untried(o.action))),
            }
        }
    }

    /// Every cast of every card the player could cast now
    /// (`queries::candidates`: wherever effects may let one be cast from), in
    /// every way its `cast_info` describes, each tried with `apply`.
    fn casts(&mut self) {
        let s = self.s;
        if s.players.iter().any(|p| !p.sideboard.is_empty())
            && queries::playable_cards(s, self.you)
                .cards
                .iter()
                .any(|p| p.outside.is_some())
        {
            self.gaps.add("casting a card from outside the game");
        }
        for (id, _) in queries::candidates(s, self.you) {
            let Some(o) = s.object(id) else { continue };
            if self.beyond_reach(self.reach.casting(id)) {
                continue;
            }
            let card = o.card.clone();
            let base = GameAction::cast(self.you, id).build();
            self.casts_of(&base);
            if card.is_modal_double_faced() {
                let back = GameAction::cast(self.you, id).back_face(true).build();
                self.casts_of(&back);
            }
            let mut special: Vec<AlternativeCost> = vec![];
            if card.cleave().is_some() {
                special.push(AlternativeCost::Cleave);
            }
            if card
                .text_changed_version(AlternativeCost::Overload)
                .is_some()
            {
                special.push(AlternativeCost::Overload);
            }
            if card
                .abilities
                .iter()
                .any(|a| matches!(a, mtg_engine_core::Ability::Bestow { .. }))
            {
                special.push(AlternativeCost::Bestow);
            }
            if card
                .abilities
                .iter()
                .any(|a| matches!(a, mtg_engine_core::Ability::Mutate(_)))
            {
                special.push(AlternativeCost::Mutate);
            }
            if card
                .abilities
                .iter()
                .any(|a| matches!(a, mtg_engine_core::Ability::Disturb(_)))
            {
                special.push(AlternativeCost::Disturb);
            }
            if card
                .abilities
                .iter()
                .any(|a| matches!(a, mtg_engine_core::Ability::MoreThanMeetsTheEye(_)))
            {
                special.push(AlternativeCost::MoreThanMeetsTheEye);
            }
            for alt in special {
                let a = GameAction::cast(self.you, id)
                    .payment(Payment {
                        alternative: Some(alt),
                        ..Payment::default()
                    })
                    .build();
                self.casts_of(&a);
            }
            if card.has_printed_keyword(mtg_engine_core::Keyword::Fuse) {
                let a = GameAction::cast(self.you, id).fused().build();
                self.casts_of(&a);
            }
        }
    }

    /// Every cast of the card `base` (a cast `playable_cards` or a
    /// decision found) casts, in every way and with every choice.
    fn casts_of(&mut self, base: &GameAction) {
        let GameAction::CastSpell {
            card,
            back_face,
            payment,
            fused,
            ..
        } = base
        else {
            return;
        };
        let Some(object) = card.object() else { return };
        let Ok(info) = without_words(|| cast_info_alone(self.s, object, *back_face)) else {
            return;
        };
        // Rule 601.3: by each permission there is to choose; from hand, also
        // with none named.
        let in_hand = self.s.player(self.you).hand.contains(&object);
        let mut by: Vec<(Option<ObjectId>, CastInfo)> = vec![];
        if info.permissions.is_empty() || in_hand {
            by.push((None, info.clone()));
        }
        by.extend(
            info.permissions
                .into_iter()
                .map(|p| (Some(p.source), *p.info)),
        );
        for (permission, info) in by {
            self.casts_by(object, *back_face, payment, *fused, permission, &info);
        }
    }

    /// Every cast of `casts_of` by one permission (`CastInfo::permissions`),
    /// with what it asks for.
    fn casts_by(
        &mut self,
        object: ObjectId,
        back_face: bool,
        payment: &Payment,
        fused: bool,
        permission: Option<ObjectId>,
        info: &CastInfo,
    ) {
        let special = payment.alternative.filter(|a| {
            matches!(
                a,
                AlternativeCost::Cleave
                    | AlternativeCost::Overload
                    | AlternativeCost::Bestow
                    | AlternativeCost::Mutate
                    | AlternativeCost::Disturb
                    | AlternativeCost::MoreThanMeetsTheEye
            )
        });
        // (way, its cast info)
        let mut ways: Vec<(Way, CastInfo)> = vec![];
        if fused {
            if let Some(f) = &info.fused {
                ways.push((Way::Fused, (*f.info).clone()));
            }
        } else if let Some(alt) = special {
            ways.push((Way::Special(alt), info.clone()));
        } else {
            if info.halves.is_empty() {
                ways.push((Way::Normal, info.clone()));
            }
            for h in &info.halves {
                if h.castable {
                    ways.push((Way::Half(h.half), (*h.info).clone()));
                }
            }
            if let Some(a) = &info.adventure
                && a.castable
            {
                ways.push((Way::Adventure, (*a.info).clone()));
            }
            if let Some(p) = &info.prototype
                && p.castable
            {
                ways.push((Way::Prototyped, (*p.info).clone()));
            }
        }
        for (way, info) in ways {
            let listed = payment.alternative;
            self.cast_way(object, back_face, permission, way, &info, listed);
        }
    }

    fn cast_way(
        &mut self,
        object: ObjectId,
        back_face: bool,
        permission: Option<ObjectId>,
        way: Way,
        info: &CastInfo,
        listed: Option<AlternativeCost>,
    ) {
        let s = self.s;
        let CastInfo {
            has_x,
            x_life: _,
            casualty: _,
            casualty_x: _,
            modes,
            mode_labels: _,
            modes_chosen_by_opponent,
            kicker: _,
            kickers,
            kicker_costs,
            multikicker,
            offspring,
            replicate,
            replicate_costs,
            repeatable,
            repeatable_costs,
            buyback,
            buyback_costs,
            flashback,
            alternative,
            alternative_mana_from: _,
            mana_from: _,
            flash_surcharge,
            own_flash,
            life_for_reduction,
            mana_for_counters,
            phyrexian: _,
            plot: _,
            plots: _,
            plotted,
            suspend: _,
            suspend_count: _,
            costs,
            choose,
            choose_x,
            same_mode_repeatable,
            choose_min,
            mode_costs: _,
            pawprint_budget,
            pawprints,
            more_modes,
            more_modes_min,
            hand_abilities: _,
            back_face: _,
            adventure: _,
            halves: _,
            fused: _,
            prototype: _,
            normally: _,
            permanent_types,
            permissions: _,
            teamwork: _,
            more_modes_with_teamwork: _,
            escalate,
            entwine,
            splice,
            x_colors,
            keyword_costs,
            foretell: _,
            foretell_action: _,
            optional_cost,
            gift,
            // An opponent who is losing pays nothing (rule 702.132a).
            assist: _,
            life_or_pay,
            labels: _,
        } = info;
        // The alternative costs it may be cast for: (alternative, instance,
        // the choices it asks for).
        let mut alts: Vec<(
            Option<AlternativeCost>,
            Option<usize>,
            Vec<queries::CostChoice>,
        )> = vec![];
        match way {
            // With what the parts of its cost that aren't mana ask for.
            Way::Special(a) => {
                let costs = keyword_costs.iter().find(|k| k.alternative == a);
                alts.push((Some(a), None, costs.map_or(vec![], |k| k.costs.clone())));
            }
            _ => {
                alts.push((None, None, vec![]));
                if flashback.is_some() {
                    alts.push((Some(AlternativeCost::Flashback), None, vec![]));
                }
                if alternative.is_some() {
                    alts.push((Some(AlternativeCost::Printed), None, vec![]));
                }
                if *plotted {
                    alts.push((Some(AlternativeCost::WithoutPayingManaCost), None, vec![]));
                }
                for k in keyword_costs {
                    alts.push((Some(k.alternative), k.instance, k.costs.clone()));
                }
                if let Some(a) = listed
                    && !alts.iter().any(|(x, _, _)| *x == Some(a))
                {
                    alts.push((Some(a), None, vec![]));
                }
                // An effect letting it be cast without paying its mana cost
                // (a play permission): tried whenever one is in effect.
                if !s.play_permissions.is_empty()
                    && !alts
                        .iter()
                        .any(|(x, _, _)| *x == Some(AlternativeCost::WithoutPayingManaCost))
                {
                    alts.push((Some(AlternativeCost::WithoutPayingManaCost), None, vec![]));
                }
            }
        }
        // Rule 601.3: cast from another zone by an effect's permission, a
        // keyword's alternative cost (evoke, impending, morph, disguise)
        // may still be paid; `cast_info` lists them from the hand only.
        if !matches!(way, Way::Special(_)) {
            for (alt, instance, _, other) in mtg_engine_core::mechanics::keyword_alternatives(
                &s.abilities_as_cast(object, self.you),
            ) {
                if alts
                    .iter()
                    .any(|(x, i, _)| *x == Some(alt) && *i == instance)
                {
                    continue;
                }
                if !other.is_empty() {
                    self.gaps.add(
                        "a keyword's alternative cost with more than mana from outside the hand",
                    );
                    continue;
                }
                if matches!(alt, AlternativeCost::Sneak | AlternativeCost::WebSlinging) {
                    if s.object(object)
                        .is_some_and(|o| o.zone != mtg_engine_core::Zone::Hand(o.owner))
                    {
                        self.gaps.add("sneak or web-slinging from outside the hand");
                    }
                    continue;
                }
                alts.push((Some(alt), instance, vec![]));
            }
        }
        if *modes_chosen_by_opponent {
            self.gaps.add("a spell whose mode the opponent chooses");
        }
        if splice.len() > 2 {
            self.gaps.add("at most two cards spliced onto a spell");
        }
        if !x_colors.is_empty() {
            self.gaps
                .add("which colors of mana pay a restricted X not enumerated");
        }
        if !mana_for_counters.is_empty() {
            self.gaps
                .add("optional mana for counters: at most 4 for each permanent");
        }
        if !replicate.is_empty() {
            self.gaps.add("replicate paid at most twice");
        }
        if !replicate_costs.is_empty() {
            self.gaps
                .add("replicate costs other than mana not enumerated");
        }
        if *choose_x {
            self.gaps.add("\"choose X\" with at most four modes");
        }
        if !repeatable.is_empty() {
            self.gaps
                .add("additional costs paid any number of times: at most 4 times");
        }
        // Optional additional costs: each a list of alternatives, each the
        // entries it adds and whether it kicks / promises the gift / pays
        // the optional cost (for the target query).
        let mut optional: Vec<Vec<(Vec<AdditionalCost>, Flags)>> = vec![];
        if !kickers.is_empty() {
            let mut opts = vec![(vec![], Flags::default())];
            if *multikicker {
                for times in 1..=4u32 {
                    let f = Flags {
                        kicked: true,
                        ..Flags::default()
                    };
                    opts.push((vec![AdditionalCost::Kicker { times }], f));
                }
                self.gaps.add("multikicker paid at most 4 times");
            } else if kickers.len() == 1 {
                for answer in costs_answers(kicker_costs.first(), 0, self.gaps) {
                    let mut e = vec![AdditionalCost::Kicker { times: 1 }];
                    e.extend(answer);
                    opts.push((
                        e,
                        Flags {
                            kicked: true,
                            ..Flags::default()
                        },
                    ));
                }
            } else {
                for set in subsets(kickers.len(), 1, kickers.len()) {
                    let per: Vec<Vec<Vec<AdditionalCost>>> = set
                        .iter()
                        .map(|&i| costs_answers(kicker_costs.get(i), 0, self.gaps))
                        .collect();
                    for combo in product(&per) {
                        let mut e: Vec<AdditionalCost> =
                            set.iter().map(|&i| AdditionalCost::KickerAt(i)).collect();
                        e.extend(combo.into_iter().flatten());
                        opts.push((
                            e,
                            Flags {
                                kicked: true,
                                ..Flags::default()
                            },
                        ));
                    }
                }
            }
            optional.push(opts);
        }
        if let Some(oc) = optional_cost {
            let mut opts = vec![(vec![], Flags::default())];
            for answer in product(
                &oc.costs
                    .iter()
                    .map(|c| costs::answers(c, 0, self.gaps))
                    .collect::<Vec<_>>(),
            ) {
                let mut e = vec![AdditionalCost::OptionalCost];
                e.extend(answer.into_iter().flatten());
                opts.push((
                    e,
                    Flags {
                        optional_cost: true,
                        ..Flags::default()
                    },
                ));
            }
            optional.push(opts);
        }
        if gift.is_some() {
            optional.push(vec![
                (vec![], Flags::default()),
                (
                    vec![AdditionalCost::Gift(PlayerId(1))],
                    Flags {
                        gift: true,
                        ..Flags::default()
                    },
                ),
            ]);
        }
        if buyback.is_some() {
            let mut opts = vec![(vec![], Flags::default())];
            for answer in product(
                &buyback_costs
                    .iter()
                    .map(|c| costs::answers(c, 0, self.gaps))
                    .collect::<Vec<_>>(),
            ) {
                let mut e = vec![AdditionalCost::Buyback];
                e.extend(answer.into_iter().flatten());
                opts.push((e, Flags::default()));
            }
            optional.push(opts);
        }
        for i in 0..offspring.len() {
            optional.push(vec![
                (vec![], Flags::default()),
                (vec![AdditionalCost::Offspring(i)], Flags::default()),
            ]);
        }
        let replicated = (0..replicate.len()).map(|i| (i, replicate_costs.get(i), 2, true));
        let repeated = (0..repeatable.len()).map(|i| (i, repeatable_costs.get(i), 4, false));
        for (i, each, most, replicate) in replicated.chain(repeated) {
            let each: &[_] = each.map_or(&[], |c| c.as_slice());
            let mut opts = vec![(vec![], Flags::default())];
            for times in 1..=most {
                let asked = each.iter().cycle().take(each.len() * times as usize);
                for answer in product(
                    &asked
                        .map(|c| costs::answers(c, 0, self.gaps))
                        .collect::<Vec<_>>(),
                ) {
                    let mut e = vec![match replicate {
                        true => AdditionalCost::Replicate { instance: i, times },
                        false => AdditionalCost::Repeatable { instance: i, times },
                    }];
                    e.extend(answer.into_iter().flatten());
                    opts.push((e, Flags::default()));
                }
            }
            optional.push(opts);
        }
        if flash_surcharge.is_some() {
            optional.push(vec![
                (vec![], Flags::default()),
                (vec![AdditionalCost::FlashSurcharge], Flags::default()),
            ]);
        }
        if *own_flash {
            optional.push(vec![
                (vec![], Flags::default()),
                (vec![AdditionalCost::OwnFlash], Flags::default()),
            ]);
        }
        for l in life_for_reduction {
            optional.push(vec![
                (vec![], Flags::default()),
                (
                    vec![AdditionalCost::LifeForReduction(l.source)],
                    Flags::default(),
                ),
            ]);
        }
        for m in mana_for_counters {
            let paid = |amount| AdditionalCost::ManaForCounters {
                source: m.source,
                amount,
            };
            let mut opts = vec![(vec![], Flags::default())];
            opts.extend((1..=4).map(|n| (vec![paid(n)], Flags::default())));
            optional.push(opts);
        }
        // Rule 702.47b: in the order chosen.
        if !splice.is_empty() {
            let mut opts = vec![(vec![], Flags::default())];
            let mut chosen: Vec<Vec<usize>> = (0..splice.len()).map(|i| vec![i]).collect();
            for i in 0..splice.len() {
                let others = (0..splice.len()).filter(|j| *j != i);
                chosen.extend(others.map(|j| vec![i, j]));
            }
            for cards in chosen {
                let asked = cards.iter().flat_map(|&i| &splice[i].costs);
                for answer in product(
                    &asked
                        .map(|c| costs::answers(c, 0, self.gaps))
                        .collect::<Vec<_>>(),
                ) {
                    let named = cards
                        .iter()
                        .map(|&i| AdditionalCost::Splice(splice[i].card));
                    let mut e: Vec<AdditionalCost> = named.collect();
                    e.extend(answer.into_iter().flatten());
                    opts.push((e, Flags::default()));
                }
            }
            optional.push(opts);
        }
        if life_or_pay.is_some() {
            optional.push(vec![
                (vec![], Flags::default()),
                (vec![AdditionalCost::PayLife], Flags::default()),
            ]);
        }
        let optional_combos = product(&optional);
        // Modes.
        let mut mode_choices = mode_choices(
            *modes,
            *choose,
            *choose_x,
            *same_mode_repeatable,
            *choose_min,
            *pawprint_budget,
            pawprints,
            *more_modes,
            *more_modes_min,
        );
        // Rule 702.42a: or every mode, for the entwine cost.
        let every_mode: Vec<usize> = (0..*modes).collect();
        if entwine.is_some() {
            mode_choices.push((None, every_mode.clone()));
        }
        let types: Vec<Option<mtg_engine_core::CardType>> = if permanent_types.is_empty() {
            vec![None]
        } else {
            permanent_types.iter().map(|t| Some(t.card_type)).collect()
        };
        // A cost instead of its mana cost can have an X that a card pays
        // ("exile a green card with mana value X").
        let from_cards = match (*has_x && alternative.is_some(), s.player(self.you)) {
            (true, you) => you.hand.iter().map(|c| mana_value(s, *c)).max(),
            _ => None,
        };
        // Working it out taps every source once.
        let x_bound = match has_x {
            true => self.mana_bound().max(from_cards.unwrap_or(0)),
            false => 0,
        };
        let x_values: Vec<u32> = if *has_x {
            (0..=x_bound + X_SLACK).collect()
        } else {
            vec![0]
        };
        for (alt, instance, alt_costs) in &alts {
            // Refused whatever the choices (when it may be cast, from where,
            // by whom): skip this way of casting it.
            let mut plain = {
                let mut b = GameAction::cast(self.you, object)
                    .back_face(back_face)
                    .permission(permission)
                    .payment(Payment {
                        alternative: *alt,
                        alternative_instance: *instance,
                        ..Payment::default()
                    });
                match way {
                    Way::Adventure => b = b.adventure(true),
                    Way::Half(h) => b = b.half(h),
                    Way::Fused => b = b.fused(),
                    Way::Prototyped => b = b.prototyped(),
                    Way::Normal | Way::Special(_) => {}
                }
                use mtg_engine_core::InvalidAction as I;
                let plain = b.build();
                let tried = unaided(s, &plain);
                let refused = tried.0.as_ref().err();
                if let Some(
                    I::WrongZone { .. }
                    | I::CannotCastLand { .. }
                    | I::NotController { .. }
                    | I::NoSuchObject(_)
                    | I::NoPriority { .. }
                    | I::WrongPlayer { .. }
                    | I::DecisionPending { .. }
                    | I::GameOver,
                ) = refused
                {
                    continue;
                }
                if flash_surcharge.is_none() && matches!(refused, Some(I::SorceryTiming)) {
                    continue;
                }
                Some((plain, tried))
            };
            for &x in &x_values {
                let mut found_at_x = false;
                // Required costs (the card's and the alternative's).
                let mut required: Vec<&queries::CostChoice> = costs.iter().collect();
                required.extend(alt_costs.iter());
                let per: Vec<Vec<Vec<AdditionalCost>>> = required
                    .iter()
                    .map(|c| costs::answers(c, x, self.gaps))
                    .collect();
                let required_combos = product(&per);
                for (mode, modes_vec) in &mode_choices {
                    // What choosing these modes costs besides mana, which
                    // the engine adds by itself.
                    let mut for_modes = vec![];
                    if let Some(entwine) = entwine
                        && *modes_vec == every_mode
                    {
                        for_modes.extend(entwine.costs.iter().cloned());
                    }
                    // Rule 702.120a: once for each beyond the first.
                    let extra = modes_vec.len().saturating_sub(1);
                    if let Some(escalate) = escalate
                        && extra > 0
                    {
                        for_modes.extend(escalate.costs.iter().cloned().map(|mut cost| {
                            cost.count = cost.count.max(1) * extra;
                            cost
                        }));
                    }
                    let for_modes: Vec<Vec<Vec<AdditionalCost>>> = for_modes
                        .iter()
                        .map(|c| costs::answers(c, x, self.gaps))
                        .collect();
                    let required_combos: Vec<Vec<Vec<AdditionalCost>>> = product(&for_modes)
                        .iter()
                        .flat_map(|named| {
                            let with = |req: &Vec<Vec<AdditionalCost>>| {
                                req.iter().chain(named).cloned().collect()
                            };
                            required_combos.iter().map(with).collect::<Vec<_>>()
                        })
                        .collect();
                    // Unless an optional cost may name one of them too.
                    let required_combos = match optional_combos.len() {
                        1 => crate::payments::one_of_each(s, None, &[], required_combos),
                        _ => required_combos,
                    };
                    for ty in &types {
                        for req in &required_combos {
                            for opt in &optional_combos {
                                let mut additional: Vec<AdditionalCost> =
                                    req.iter().flatten().cloned().collect();
                                let mut flags = Flags::default();
                                for (e, f) in opt {
                                    additional.extend(e.iter().cloned());
                                    flags = flags.or(*f);
                                }
                                let teamwork = additional
                                    .iter()
                                    .any(|a| matches!(a, AdditionalCost::Teamwork(_)));
                                let mut builder = GameAction::cast(self.you, object)
                                    .x(x)
                                    .mode(*mode)
                                    .modes(modes_vec.clone())
                                    .back_face(back_face)
                                    .permanent_type(*ty)
                                    .permission(permission)
                                    .payment(Payment {
                                        additional: additional.clone(),
                                        alternative: *alt,
                                        alternative_instance: *instance,
                                        ..Payment::default()
                                    });
                                match way {
                                    Way::Adventure => builder = builder.adventure(true),
                                    Way::Half(h) => builder = builder.half(h),
                                    Way::Fused => builder = builder.fused(),
                                    Way::Prototyped => builder = builder.prototyped(),
                                    Way::Normal | Way::Special(_) => {}
                                }
                                let base = builder.build();
                                // What it costs is known before its targets
                                // are: too much, whatever they are, and
                                // there's no need to choose them.
                                let tried = match plain.take_if(|(plain, _)| *plain == base) {
                                    Some((_, tried)) => tried,
                                    None => unaided(s, &base),
                                };
                                if self.sources().too_costly(s, &base, &tried.1) {
                                    continue;
                                }
                                let mut q = TargetQuery::spell(object)
                                    .mode(*mode)
                                    .modes(modes_vec.clone())
                                    .kicked(flags.kicked)
                                    .back_face(back_face)
                                    .transformed(matches!(
                                        alt,
                                        Some(
                                            AlternativeCost::Disturb
                                                | AlternativeCost::MoreThanMeetsTheEye
                                        )
                                    ))
                                    .cleaved(*alt == Some(AlternativeCost::Cleave))
                                    .overloaded(*alt == Some(AlternativeCost::Overload))
                                    .bestowed(*alt == Some(AlternativeCost::Bestow))
                                    .mutating(*alt == Some(AlternativeCost::Mutate))
                                    .adventure(way == Way::Adventure)
                                    .gift(flags.gift)
                                    .teamwork(teamwork)
                                    .optional_cost(flags.optional_cost)
                                    .awaken(*alt == Some(AlternativeCost::Printed));
                                q.fused = way == Way::Fused;
                                let spliced = |a: &AdditionalCost| match a {
                                    AdditionalCost::Splice(card) => Some(*card),
                                    _ => None,
                                };
                                q.splice = additional.iter().filter_map(spliced).collect();
                                if let Way::Half(h) = way {
                                    q.half = Some(h);
                                }
                                // Rules 702.37c / 702.168b: face down, it's a
                                // creature spell with no text.
                                let face_down = matches!(
                                    alt,
                                    Some(AlternativeCost::Morph | AlternativeCost::Disguise)
                                );
                                let vectors = match face_down {
                                    true => Some(vec![vec![]]),
                                    false => target_vectors(s, self.you, &q, Some(x), self.gaps),
                                };
                                let Some(vectors) = vectors else { continue };
                                let cost = tried.1.casting;
                                let mut tried = Some(tried);
                                for targets in vectors {
                                    let tried = tried.take_if(|_| targets.is_empty());
                                    let mut a = base.clone();
                                    if let GameAction::CastSpell { targets: t, .. } = &mut a {
                                        *t = targets;
                                    }
                                    let before = self.out.len();
                                    self.paid_at(a, cost.as_ref(), tried);
                                    if self.out.len() > before {
                                        found_at_x = true;
                                    }
                                }
                            }
                        }
                    }
                }
                // Past what the mana could pay, X stops at the first value
                // nothing pays (a larger X costs more).
                if *has_x && !found_at_x && x > x_bound {
                    break;
                }
            }
        }
    }

    fn activations(&mut self) {
        let s = self.s;
        let elsewhere = queries::candidates(s, self.you)
            .into_iter()
            .map(|(id, _)| id);
        for id in s.battlefield.iter().copied().chain(elsewhere) {
            if !queries::may_have_abilities_for(s, self.you, id) {
                continue;
            }
            if self.beyond_reach(self.reach.activating(id)) {
                continue;
            }
            for info in without_words(|| abilities_for(s, id, self.you, None)) {
                if info.kind != AbilityKind::Activated || info.mana_ability {
                    continue;
                }
                if !can_activate(s, self.you, id, info.index) {
                    continue;
                }
                let before = self.out.len();
                self.activations_of(id, &info);
                if self.out.len() == before {
                    self.gaps
                        .add("an ability that can be activated, but no way was found");
                }
                self.mark_free(before, id);
            }
        }
    }

    /// Marks the activations that cost nothing (`Move::free`) among the moves
    /// from `from` on, all of one of `source`'s abilities.
    fn mark_free(&mut self, from: usize, source: ObjectId) {
        let s = self.s;
        // What other costs use up: its counters, the player's, their cards.
        let left = |s: &GameState| {
            let counters = s.object(source).map(|o| o.counters.values().sum::<u32>());
            let you = s.player(self.you);
            let cards = you.hand.len() + you.library.len() + you.graveyard.len();
            (counters.unwrap_or(0) + you.counters.values().sum::<u32>()) as usize + cards
        };
        for m in &mut self.out[from..] {
            let (Some(p), Some(after)) = (payment_of(&m.action), &m.applied) else {
                continue;
            };
            m.free = p.mana_sources.is_empty()
                && p.additional.is_empty()
                && p.pool.is_none()
                && p.phyrexian_life == 0
                && p.alternative.is_none()
                && after.player(self.you).mana_pool == s.player(self.you).mana_pool
                && after.player(self.you).life == s.player(self.you).life
                && after.object(source).map(|o| o.tapped) == s.object(source).map(|o| o.tapped)
                && left(after) >= left(s);
        }
    }

    /// The ways to activate the ability `info` tells of (with X not chosen).
    fn activations_of(&mut self, id: ObjectId, info: &queries::AbilityInfo) {
        let s = self.s;
        let (index, has_x) = (info.index, info.has_x);
        let xs: Vec<u32> = if has_x {
            (0..=self.mana_bound() + X_SLACK).collect()
        } else {
            vec![0]
        };
        let modes: Vec<Option<usize>> = if info.modes.is_empty() {
            vec![None]
        } else {
            (0..info.modes.len()).map(Some).collect()
        };
        let alts: Vec<Option<AlternativeCost>> = if info.alternative.is_some() {
            vec![None, Some(AlternativeCost::Allowed)]
        } else {
            vec![None]
        };
        for &x in &xs {
            let mut found_at_x = false;
            let with_x = if has_x {
                without_words(|| abilities_for(s, id, self.you, Some(x)))
            } else {
                vec![]
            };
            // Only what an ability with X costs hangs on the number.
            let info = match with_x.iter().find(|i| i.index == index) {
                Some(with_x) => with_x,
                None if has_x => continue,
                None => info,
            };
            debug_assert!(
                has_x
                    || without_words(|| abilities_for(s, id, self.you, Some(x)))
                        .iter()
                        .any(|i| i.index == index && i.costs == info.costs)
            );
            let per: Vec<Vec<Vec<AdditionalCost>>> = info
                .costs
                .iter()
                .map(|c| costs::answers(c, x, self.gaps))
                .collect();
            // The first of the costs that asks for the same as each.
            let asks: Vec<usize> = info
                .costs
                .iter()
                .map(|c| info.costs.iter().position(|o| o == c).unwrap())
                .collect();
            let cost_combos = crate::payments::one_of_each(s, Some(id), &asks, product(&per));
            for mode in &modes {
                let q = TargetQuery::ability(id, index).mode(*mode);
                let Some(vectors) = target_vectors(s, self.you, &q, Some(x), self.gaps) else {
                    continue;
                };
                for alt in &alts {
                    for combo in &cost_combos {
                        for targets in &vectors {
                            let mut b = GameAction::activate(self.you, id, index)
                                .targets(targets.clone())
                                .x(x)
                                .payment(Payment {
                                    additional: combo.iter().flatten().cloned().collect(),
                                    alternative: *alt,
                                    ..Payment::default()
                                });
                            if let Some(m) = mode {
                                b = b.mode(*m);
                            }
                            let before = self.out.len();
                            self.paid(b.build());
                            if self.out.len() > before {
                                found_at_x = true;
                            }
                        }
                    }
                }
            }
            if has_x && !found_at_x && x > self.mana_bound() {
                break;
            }
        }
    }

    /// Mana abilities activated on their own (mana floated in the pool):
    /// one source of each class of interchangeable ones (see `payments`),
    /// with each mana it may add.
    ///
    /// A *pure* activation (it only taps its source and adds mana: nothing
    /// else in the state or on the board changes, nothing triggers) commutes
    /// with every action that neither touches its source nor reads the pool
    /// or the source's tapped status, and the mana it floats is otherwise
    /// only spent by a payment, which can tap the source itself (minimal
    /// payments, `payments`). So a pure float is only offered where it can
    /// matter: before the top of the stack resolves when the resolution
    /// doesn't commute with it (it untaps, removes or changes the source,
    /// reads the pool...), when some move's costs name the source, or
    /// everywhere when the game has a card that asks for a *tapped*
    /// permanent (`Context::full_floats`). Any other activation (it
    /// triggers, costs more than tapping, takes mana, changes the board) is
    /// always offered.
    fn floats(&mut self, ctx: &Context) {
        let s = self.s;
        let srcs = self.sources();
        let named_in_costs = |out: &[Move], id: ObjectId| {
            out.iter().any(|m| {
                payment_of(&m.action)
                    .is_some_and(|p| p.additional.iter().any(|c| names_object(c, id)))
            })
        };
        let mut passed = self.passed.take();
        // One activation per class of interchangeable sources.
        for first in srcs.distinct() {
            let src = &srcs.sources[first];
            let infos = {
                let _t = crate::prof::time(10);
                without_words(|| abilities_for(s, src.object, self.you, None))
            };
            let Some(info) = infos.iter().find(|a| a.index == src.ability) else {
                continue;
            };
            if info.has_x {
                self.gaps.add("mana ability with X activated on its own");
                continue;
            }
            let per: Vec<Vec<Vec<AdditionalCost>>> = info
                .costs
                .iter()
                .map(|c| costs::answers(c, 0, self.gaps))
                .collect();
            let named = named_in_costs(&self.out, src.object);
            for (way, v) in srcs.variants_of(first).into_iter().enumerate() {
                for combo in product(&per) {
                    let mut additional: Vec<AdditionalCost> = combo.into_iter().flatten().collect();
                    additional.extend(v.1.iter().cloned());
                    let a = GameAction::activate(self.you, src.object, src.ability)
                        .mana_choice(v.0)
                        .payment(Payment {
                            additional,
                            ..Payment::default()
                        })
                        .build();
                    let alone = match per[..] {
                        [] => srcs.for_free(s, self.you, first, way),
                        _ => None,
                    };
                    let paid = match alone {
                        Some(after) => vec![(a, after.clone())],
                        None => payments(s, &srcs, &a, None, None, self.gaps),
                    };
                    for (a, after) in paid {
                        let keep = ctx.full_floats
                            || named
                            || srcs.takes_mana(first)
                            || {
                                let _t = crate::prof::time(11);
                                !pure_float(s, &self.as_it_is, &after, src.object)
                            }
                            || (!s.stack.is_empty() && {
                                let _t = crate::prof::time(12);
                                !commutes_with_pass(s, &a, &after, src.object, &mut passed)
                            });
                        if keep {
                            self.out.push(Move {
                                action: a,
                                applied: Some(after),
                                free: false,
                            });
                        }
                    }
                }
            }
        }
        self.passed = passed;
    }

    fn specials(&mut self) {
        let s = self.s;
        // Foretell, from hand, and plot, from there or where an effect lets
        // it (rule 702.170f).
        for (card, zone) in queries::candidates(s, self.you) {
            for i in 0..mtg_engine_core::mechanics::plot::plot_costs(s, self.you, card).len() {
                let a = GameAction::plot(self.you, card).ability(i).build();
                self.paid(a);
            }
            // Its own, or one an effect gives it (rule 702.143d).
            let foretell =
                |a: &mtg_engine_core::Ability| matches!(a, mtg_engine_core::Ability::Foretell(_));
            if zone == Zone::Hand(self.you) && s.ability_list(card).iter().any(foretell) {
                self.paid(GameAction::Foretell {
                    player: self.you,
                    card,
                    payment: Payment::default(),
                });
            }
        }
        for o in queries::suspend_options(s, self.you) {
            if o.count.is_none() {
                self.gaps.add("suspend X not enumerated");
                continue;
            }
            self.paid(GameAction::suspend(self.you, o.card).build());
        }
        for o in queries::face_up_options(s, self.you) {
            if o.has_x {
                self.gaps.add("turning face up for a cost with X");
            }
            for additional in costs_answers(Some(&o.costs), 0, self.gaps) {
                let a = GameAction::turn_face_up(self.you, o.permanent)
                    .payment(Payment {
                        alternative: o.alternative,
                        additional,
                        ..Payment::default()
                    })
                    .build();
                self.paid(a);
            }
        }
        for o in queries::unlock_options(s, self.you) {
            let a = GameAction::unlock(self.you, o.permanent, o.door, Payment::default());
            self.paid(a);
        }
        for o in queries::special_actions(s, self.you) {
            for additional in costs_answers(Some(&o.costs), 0, self.gaps) {
                let a = GameAction::TakeSpecialAction {
                    player: self.you,
                    index: o.index,
                    payment: Payment {
                        additional,
                        ..Payment::default()
                    },
                };
                self.paid(a);
            }
        }
        if queries::companion_option(s, self.you).is_some() {
            let a = GameAction::PutCompanionIntoHand {
                player: self.you,
                payment: Payment::default(),
            };
            self.paid(a);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    Normal,
    Adventure,
    Half(SplitHalf),
    Fused,
    Prototyped,
    /// Cleave, overload, bestow, mutate, disturb or More Than Meets the Eye:
    /// the way `playable_cards` lists.
    Special(AlternativeCost),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Flags {
    kicked: bool,
    gift: bool,
    optional_cost: bool,
}

impl Flags {
    fn or(self, o: Flags) -> Flags {
        Flags {
            kicked: self.kicked || o.kicked,
            gift: self.gift || o.gift,
            optional_cost: self.optional_cost || o.optional_cost,
        }
    }
}

fn costs_answers(
    c: Option<&Vec<queries::CostChoice>>,
    x: u32,
    gaps: &mut Gaps,
) -> Vec<Vec<AdditionalCost>> {
    let Some(c) = c else { return vec![vec![]] };
    product(
        &c.iter()
            .map(|c| costs::answers(c, x, gaps))
            .collect::<Vec<_>>(),
    )
    .into_iter()
    .map(|v| v.into_iter().flatten().collect())
    .collect()
}

/// Every choice of modes (rule 700.2): `(mode, modes)` as `CastSpell`
/// names them.
#[allow(clippy::too_many_arguments)]
fn mode_choices(
    modes: usize,
    choose: u32,
    choose_x: bool,
    repeatable: bool,
    choose_min: Option<u32>,
    pawprint_budget: Option<u32>,
    pawprints: &[u32],
    more_modes: Option<u32>,
    more_modes_min: Option<u32>,
) -> Vec<(Option<usize>, Vec<usize>)> {
    if modes == 0 {
        return vec![(None, vec![])];
    }
    let mut out: Vec<(Option<usize>, Vec<usize>)> = vec![];
    // Rule 107.3a: as many as X (refused with any other X).
    if choose_x {
        out.push((None, vec![]));
        for k in 1..=4 {
            let sets = if repeatable {
                crate::gaps::multisets(modes, k)
            } else {
                subsets(modes, k, k)
            };
            out.extend(sets.into_iter().map(|m| (None, m)));
        }
        return out;
    }
    if let Some(budget) = pawprint_budget {
        // Any modes whose pawprints add up to at most the budget.
        for k in 1..=budget as usize {
            for m in crate::gaps::multisets(modes, k) {
                if !repeatable && m.windows(2).any(|w| w[0] == w[1]) {
                    continue;
                }
                let total: u32 = m
                    .iter()
                    .map(|&i| pawprints.get(i).copied().unwrap_or(1))
                    .sum();
                if total <= budget {
                    out.push((None, m));
                }
            }
        }
        out.push((None, vec![]));
        return out;
    }
    let most = choose.max(more_modes.unwrap_or(0)).max(1) as usize;
    let least = choose_min
        .unwrap_or(choose)
        .min(more_modes_min.unwrap_or(u32::MAX))
        .max(1) as usize;
    // A spell that may choose several modes (rule 700.2d; spree 702.172a)
    // may name a single one as `modes` too.
    let several = most > 1 || choose_min.is_some();
    for k in least..=most {
        if k == 1 {
            for i in 0..modes {
                out.push((Some(i), vec![]));
                if several {
                    out.push((None, vec![i]));
                }
            }
            continue;
        }
        let sets: Vec<Vec<usize>> = if repeatable {
            crate::gaps::multisets(modes, k)
        } else {
            subsets(modes, k, k)
        };
        for m in sets {
            out.push((None, m));
        }
    }
    out
}

// ----- decisions --------------------------------------------------------------

fn option(you: PlayerId, i: usize) -> GameAction {
    GameAction::ChooseOption {
        player: you,
        option: i,
    }
}

fn objects(you: PlayerId, o: Vec<ObjectId>) -> GameAction {
    GameAction::ChooseObjects {
        player: you,
        objects: o,
    }
}

/// At most this many answers to one decision.
const MAX_DECISION_ANSWERS: usize = 20_000;

/// Every subset of `c` with between `min` and `max` elements, each as a
/// `ChooseObjects`; with `ordered`, every ordering of each.
fn object_answers(
    you: PlayerId,
    c: &[ObjectId],
    min: usize,
    max: usize,
    ordered: bool,
    gaps: &mut Gaps,
) -> Vec<GameAction> {
    // One more than are kept shows that there are more: ten cards in any
    // order are millions, never all made.
    let cap = MAX_DECISION_ANSWERS + 1;
    let mut out = vec![];
    for set in subsets_capped(c.len(), min, max, cap) {
        let picked: Vec<ObjectId> = set.iter().map(|&i| c[i]).collect();
        if ordered && picked.len() > 1 {
            let orders = permutations_capped(&picked, cap - out.len());
            out.extend(orders.into_iter().map(|o| objects(you, o)));
        } else {
            out.push(objects(you, picked));
        }
        if out.len() >= cap {
            gaps.add("over 20000 answers to a decision (first ones)");
            out.pop();
            break;
        }
    }
    out
}

/// Every answer to the player's pending decision, as `queries::asked`
/// describes it.
fn decision_answers(s: &GameState, ctx: &Context, gaps: &mut Gaps) -> Vec<Move> {
    let Some(asked) = queries::asked(s) else {
        return vec![];
    };
    let named = |names: Vec<String>| {
        names
            .into_iter()
            .map(|name| GameAction::ChooseName {
                player: ctx.you,
                name,
            })
            .collect()
    };
    let aimed = |targets| GameAction::ChooseTargets {
        player: ctx.you,
        targets,
    };
    let actions: Vec<GameAction> = match asked {
        Asked::Attackers => return attack_declarations(s, ctx, gaps),
        Asked::Blockers { .. } => {
            gaps.add("the player declaring blockers");
            vec![]
        }
        Asked::Mulligan { .. } => vec![GameAction::KeepHand { player: ctx.you }],
        Asked::Objects {
            from,
            min,
            max,
            or_none,
            ordered,
            ..
        } => {
            let mut v = object_answers(ctx.you, &from, min, max, ordered, gaps);
            if or_none && min > 0 {
                v.insert(0, objects(ctx.you, vec![]));
            }
            v
        }
        Asked::Option { options, .. } => options.into_iter().map(|i| option(ctx.you, i)).collect(),
        Asked::Several { labels } => (1..1 << labels.len()).map(|i| option(ctx.you, i)).collect(),
        Asked::Name { names, .. } => named(up_to_equivalence(s, names)),
        Asked::CardName { .. } => {
            gaps.add("naming a card (names not enumerated)");
            named(names_in_game(s))
        }
        Asked::Number {
            min, max, or_zero, ..
        } => {
            let max = max.unwrap_or_else(|| {
                gaps.add("choosing a number with no maximum (20 of them)");
                min + 20
            });
            let zero = (or_zero && min > 0).then_some(0);
            zero.into_iter()
                .chain(min..=max)
                .map(|n| option(ctx.you, n as usize))
                .collect()
        }
        Asked::Division {
            among,
            amount,
            answer,
        } => divisions(&among, amount)
            .into_iter()
            .map(|named| match answer {
                DivisionAnswer::Targets => aimed(named),
                DivisionAnswer::Objects => objects(
                    ctx.you,
                    named
                        .into_iter()
                        .filter_map(|t| match t {
                            Target::Object(id) => Some(id),
                            _ => None,
                        })
                        .collect(),
                ),
            })
            .collect(),
        Asked::CombatDamage {
            amount,
            among,
            trample_to,
            as_though_unblocked,
            divided_among,
            undivided,
            over_planeswalker,
        } => {
            let mut recipients: Vec<(Target, u32)> = among
                .iter()
                .map(|(b, _)| (Target::Object(*b), amount))
                .collect();
            for t in trample_to
                .into_iter()
                .chain(as_though_unblocked)
                .chain(divided_among)
                .chain(over_planeswalker.map(|(_, player)| player))
            {
                if !recipients.iter().any(|(r, _)| *r == t) {
                    recipients.push((t, amount));
                }
            }
            divisions(&recipients, amount)
                .into_iter()
                // Only ever all of it to one of them.
                .filter(|named| !undivided || named.iter().all(|t| *t == named[0]))
                .map(|named| {
                    let mut assignment: Vec<DamageAssignment> = vec![];
                    for target in named {
                        match assignment.last_mut() {
                            Some(last) if last.target == target => last.amount += 1,
                            _ => assignment.push(DamageAssignment { target, amount: 1 }),
                        }
                    }
                    GameAction::AssignCombatDamage {
                        player: ctx.you,
                        assignment,
                    }
                })
                .collect()
        }
        Asked::Targets { .. } => target_vectors(s, ctx.you, &TargetQuery::pending(), None, gaps)
            .unwrap_or_default()
            .into_iter()
            .map(aimed)
            .collect(),
        Asked::AnyOf { among } => subsets(among.len(), 0, among.len())
            .into_iter()
            .map(|set| aimed(set.into_iter().map(|i| among[i]).collect()))
            .collect(),
        Asked::Payment { .. } => return payment_answers(s, ctx, gaps),
        Asked::Play {
            cards,
            lands,
            may_decline,
            ..
        } => {
            let mut v: Vec<Move> = may_decline
                .then(|| Move::untried(option(ctx.you, 0)))
                .into_iter()
                .collect();
            v.extend(cast_answers(s, ctx, &cards, gaps));
            // Rule 712.8c: a modal double-faced card's either land face.
            let pending = queries::pending_cast(s);
            let backs = pending.as_ref().map(|p| p.playable_back_faces.clone());
            let backs = backs.unwrap_or_default();
            for l in lands {
                for back_face in [false, true] {
                    if !back_face || backs.contains(&l) {
                        let play = GameAction::play_land(ctx.you, l).back_face(back_face);
                        v.push(Move::untried(play.build()));
                    }
                }
            }
            return v;
        }
        Asked::ManaAbility {
            permanents,
            may_stop,
        } => {
            let mut v = mana_ability_answers(s, ctx.you, &permanents, gaps);
            if may_stop {
                v.insert(0, option(ctx.you, 0));
            }
            v
        }
    };
    actions.into_iter().map(Move::untried).collect()
}

/// Every way to name some of `among` once for each of `amount`, each at most
/// as often as listed with it.
fn divisions(among: &[(Target, u32)], amount: u32) -> Vec<Vec<Target>> {
    let Some(((target, most), rest)) = among.split_first() else {
        return if amount == 0 { vec![vec![]] } else { vec![] };
    };
    (0..=amount.min(*most))
        .flat_map(|n| {
            divisions(rest, amount - n).into_iter().map(move |after| {
                std::iter::repeat_n(*target, n as usize)
                    .chain(after)
                    .collect()
            })
        })
        .collect()
}

/// Rule 202.3: the mana value of a card in a hand or a graveyard.
fn mana_value(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).map_or(0, |o| o.card.mana_value())
}

/// Paying the cost an effect asks for, or not.
fn payment_answers(s: &GameState, ctx: &Context, gaps: &mut Gaps) -> Vec<Move> {
    let mut v = vec![Move::untried(GameAction::PayCost {
        player: ctx.you,
        payment: None,
    })];
    let Some(Asked::Payment {
        costs,
        any_number_of_times,
        has_x,
        ..
    }) = queries::asked(s)
    else {
        return v;
    };
    if any_number_of_times {
        gaps.add("a cost paid any number of times (at most 4)");
    }
    let named: Vec<_> = costs.iter().map(|c| costs::answers(c, 0, gaps)).collect();
    let most = if any_number_of_times { 4 } else { 0 };
    // Rule 107.3: X is the mana put up beyond the rest of the cost.
    let mut for_x: Vec<ManaSource> = vec![];
    if has_x {
        gaps.add("an X paid as an effect resolves (sources in order, one mana type each)");
        for m in mana_sources(s, ctx.you) {
            if m.choices.is_empty() && !for_x.iter().any(|x| x.source == m.object) {
                let kind = m.options.first().copied();
                for_x.push(ManaSource::new(m.object, m.ability, kind));
            }
        }
    }
    let mut g = Gen::new(s, ctx, gaps);
    for additional in product(&named) {
        for times in u32::from(most > 0)..=most {
            let before = g.out.len();
            g.paid(GameAction::PayCost {
                player: ctx.you,
                payment: Some(Payment {
                    additional: additional.iter().flatten().cloned().collect(),
                    times,
                    ..Payment::default()
                }),
            });
            let Some(least) = g.out.get(before).map(|m| m.action.clone()) else {
                continue;
            };
            let GameAction::PayCost {
                payment: Some(paid),
                ..
            } = &least
            else {
                continue;
            };
            let used = |x: &&ManaSource| !paid.mana_sources.iter().any(|m| m.source == x.source);
            let more: Vec<ManaSource> = for_x.iter().filter(used).cloned().collect();
            for n in 1..=more.len() {
                let mut paid = paid.clone();
                paid.mana_sources.extend_from_slice(&more[..n]);
                g.out.push(Move::untried(GameAction::PayCost {
                    player: ctx.you,
                    payment: Some(paid),
                }));
            }
        }
    }
    v.extend(g.out);
    v
}

/// Activating a mana ability of one of `permanents`, as an effect asks.
pub fn mana_ability_answers(
    s: &GameState,
    you: PlayerId,
    permanents: &[ObjectId],
    gaps: &mut Gaps,
) -> Vec<GameAction> {
    gaps.add("a mana ability an effect has a player activate (one way for each)");
    let mut v = vec![];
    for &id in permanents {
        for info in without_words(|| abilities_for(s, id, you, None)) {
            if !info.mana_ability {
                continue;
            }
            let Some(found) = activation_action(s, you, id, info.index) else {
                continue;
            };
            let mut kinds: Vec<_> = info.mana_options.iter().copied().map(Some).collect();
            if kinds.is_empty() {
                kinds.push(None);
            }
            for kind in kinds {
                let mut a = found.clone();
                if let GameAction::ActivateAbility { mana_choice, .. } = &mut a
                    && mana_choice.is_some()
                {
                    *mana_choice = kind;
                }
                v.push(a);
            }
        }
    }
    v
}

/// Casting one of `cards` as an effect lets it be cast (rule 608.2g).
fn cast_answers(s: &GameState, ctx: &Context, cards: &[ObjectId], gaps: &mut Gaps) -> Vec<Move> {
    let pending = queries::pending_cast(s);
    let alternative = pending.as_ref().and_then(|p| p.alternative);
    let mut g = Gen::new(s, ctx, gaps);
    for &c in cards {
        if pending.as_ref().is_some_and(|p| !p.castable.contains(&c)) {
            continue;
        }
        // Rule 712.8c: either face of a modal double-faced card.
        let two_faces = s.object(c).is_some_and(|o| o.card.double_faced.is_some());
        let cast = || {
            GameAction::cast(ctx.you, c).payment(Payment {
                alternative,
                ..Payment::default()
            })
        };
        for back_face in [false, true].into_iter().take(1 + usize::from(two_faces)) {
            g.casts_of(&cast().back_face(back_face).build());
        }
        // Rule 702.102a: both halves of a split card with fuse.
        g.casts_of(&cast().fused().build());
    }
    g.out
}

/// Creature types the engine's own rules name (tokens its mechanics make:
/// amass, embalm, eternalize, awaken, assimilate, champion; the party).
const ENGINE_CREATURE_TYPES: [&str; 11] = [
    "Army",
    "Borg",
    "Cleric",
    "Elemental",
    "Elf",
    "Faerie",
    "Goblin",
    "Rogue",
    "Warrior",
    "Wizard",
    "Zombie",
];

/// `names` up to equivalence, when they're creature types (rule 205.3m):
/// those named anywhere in the game (the state, every object's definitions,
/// the card table: what the game's cards can bring in) or by the engine's
/// rules, and one named nowhere.
///
/// Sound because creature types are only compared for equality, with
/// names read from definitions, objects (an earlier choice is in the
/// state) and the rules: two types named nowhere are interchangeable (a
/// renaming of one into the other maps every line from either choice onto a
/// line from the other), so one of them stands for all.
fn up_to_equivalence(s: &GameState, names: Vec<String>) -> Vec<String> {
    use mtg_engine_core::subtypes::CREATURE_TYPES;
    if names.len() < CREATURE_TYPES.len() / 2
        || !names.iter().all(|n| CREATURE_TYPES.contains(&n.as_str()))
    {
        return names;
    }
    let mut named: std::collections::BTreeSet<&'static str> =
        ENGINE_CREATURE_TYPES.iter().copied().collect();
    fn strings(v: &serde_json::Value, out: &mut Vec<String>) {
        match v {
            serde_json::Value::String(t) => out.push(t.clone()),
            serde_json::Value::Array(a) => a.iter().for_each(|x| strings(x, out)),
            serde_json::Value::Object(m) => {
                for (k, x) in m {
                    out.push(k.clone());
                    strings(x, out);
                }
            }
            _ => {}
        }
    }
    let mut found: Vec<String> = vec![];
    strings(&serde_json::to_value(s).unwrap_or_default(), &mut found);
    for o in s.objects.values().chain(s.last_known.unnoted().values()) {
        strings(
            &serde_json::to_value(&*o.card).unwrap_or_default(),
            &mut found,
        );
        if let Some(c) = &o.original_card {
            strings(&serde_json::to_value(&**c).unwrap_or_default(), &mut found);
        }
    }
    for (_, c) in s.card_table.iter() {
        strings(&serde_json::to_value(&**c).unwrap_or_default(), &mut found);
    }
    for p in &s.players {
        strings(
            &serde_json::to_value(&p.sideboard).unwrap_or_default(),
            &mut found,
        );
    }
    for t in &found {
        if let Some(t) = CREATURE_TYPES.iter().find(|c| **c == t.as_str()) {
            named.insert(t);
        }
    }
    let fresh = names.iter().find(|n| !named.contains(n.as_str())).cloned();
    names
        .into_iter()
        .filter(|n| named.contains(n.as_str()) || Some(n) == fresh.as_ref())
        .collect()
}

/// Names a "choose a name" decision could be answered with: the names of
/// the cards and their creature types in the game.
fn names_in_game(s: &GameState) -> Vec<String> {
    let mut names: Vec<String> = vec![];
    for o in s.objects.values() {
        if !names.contains(&o.card.name) {
            names.push(o.card.name.clone());
        }
        for t in &o.card.subtypes {
            let t = format!("{t:?}").trim_matches('"').to_string();
            if !names.contains(&t) {
                names.push(t);
            }
        }
    }
    names
}

/// Every way to declare these attackers in bands (rule 702.22c), none
/// included: each a list of bands, no creature in two.
fn bandings(
    s: &GameState,
    you: PlayerId,
    attackers: &[AttackDeclaration],
    gaps: &mut Gaps,
) -> Vec<Vec<Vec<ObjectId>>> {
    let options = |bands: &[Vec<ObjectId>], chosen: &[ObjectId]| {
        let mut action = GameAction::declare_attackers(you, attackers.to_vec());
        for band in bands {
            action = action.band(band);
        }
        queries::band_options(s, &action.build(), chosen)
            .expect("the options of a declaration of attackers")
    };
    let mut out = vec![vec![]];
    if options(&[], &[]).may_add.is_empty() {
        return out;
    }
    if attackers.len() > 8 {
        gaps.add("bands of more than 8 attackers");
        return out;
    }
    // Each attacker in turn joins a band made before it or starts its own;
    // what isn't a band of two or more in the end isn't one.
    for a in attackers {
        out = out
            .into_iter()
            .flat_map(|bands: Vec<Vec<ObjectId>>| {
                let joined = (0..bands.len()).map(|i| {
                    let mut bands = bands.clone();
                    bands[i].push(a.attacker);
                    bands
                });
                let mut alone = bands.clone();
                alone.push(vec![a.attacker]);
                joined.chain([alone]).collect::<Vec<_>>()
            })
            .collect();
    }
    out.into_iter()
        .map(|bands| {
            bands
                .into_iter()
                .filter(|b| b.len() > 1)
                .collect::<Vec<_>>()
        })
        .filter(|bands| bands.iter().all(|b| options(&[], b).complete))
        .collect()
}

/// Every declaration of attackers (rule 508.1): each creature attacks one
/// of what it may attack or stays back, exerted or not, enlisting or not, in
/// any bands they can form (702.22c).
fn attack_declarations(s: &GameState, ctx: &Context, gaps: &mut Gaps) -> Vec<Move> {
    let opts = attack_options(s, ctx.you);
    // Per attacker: None, or each target.
    let per: Vec<Vec<Option<mtg_engine_core::AttackTarget>>> = opts
        .iter()
        .map(|o| {
            std::iter::once(None)
                .chain(o.targets.iter().cloned().map(Some))
                .collect()
        })
        .collect();
    let total: usize = per.iter().map(|v| v.len()).product();
    if total > 50_000 {
        gaps.add("over 50000 attack declarations");
        return vec![];
    }
    let mut out = vec![];
    for choice in product(&per) {
        let attackers: Vec<AttackDeclaration> = opts
            .iter()
            .zip(&choice)
            .filter_map(|(o, t)| {
                (*t).map(|target| AttackDeclaration {
                    attacker: o.attacker,
                    target,
                })
            })
            .collect();
        let attacking: Vec<ObjectId> = attackers.iter().map(|a| a.attacker).collect();
        // Exert: any subset of the attackers that may exert.
        let exertable: Vec<ObjectId> = opts
            .iter()
            .filter(|o| o.can_exert && attacking.contains(&o.attacker))
            .map(|o| o.attacker)
            .collect();
        // Enlist: each attacker with enlist enlists one non-attacking
        // creature or none (one instance each).
        let enlisting: Vec<(ObjectId, Vec<ObjectId>)> = opts
            .iter()
            .filter(|o| o.enlist_instances > 0 && attacking.contains(&o.attacker))
            .map(|o| {
                (
                    o.attacker,
                    o.enlist
                        .iter()
                        .copied()
                        .filter(|c| !attacking.contains(c))
                        .collect(),
                )
            })
            .collect();
        if opts.iter().any(|o| o.enlist_instances > 1) {
            gaps.add("several enlist instances (one each)");
        }
        let enlist_per: Vec<Vec<Option<ObjectId>>> = enlisting
            .iter()
            .map(|(_, c)| {
                std::iter::once(None)
                    .chain(c.iter().copied().map(Some))
                    .collect()
            })
            .collect();
        let bandings = bandings(s, ctx.you, &attackers, gaps);
        for exert in subsets(exertable.len(), 0, exertable.len()) {
            for (en, bands) in product(&enlist_per)
                .into_iter()
                .flat_map(|en| bandings.iter().map(move |b| (en.clone(), b.clone())))
            {
                let mut used: Vec<ObjectId> = vec![];
                let mut enlist = vec![];
                let mut clash = false;
                for ((attacker, _), c) in enlisting.iter().zip(&en) {
                    if let Some(c) = c {
                        if used.contains(c) {
                            clash = true;
                        }
                        used.push(*c);
                        enlist.push(EnlistDeclaration {
                            attacker: *attacker,
                            creature: *c,
                        });
                    }
                }
                if clash {
                    continue;
                }
                let action = GameAction::DeclareAttackers {
                    player: ctx.you,
                    attackers: attackers.clone(),
                    payment: Payment::default(),
                    enlist,
                    exert: exert.iter().map(|&i| exertable[i]).collect(),
                    bands,
                };
                match apply(s, action.clone(), &flags()) {
                    Ok(after) => out.push(Move {
                        action,
                        applied: Some(after),
                        free: false,
                    }),
                    Err(_) if !attackers.is_empty() => {
                        // A cost to attack (rules 508.1h-j): every payment.
                        let srcs = Sources::of(s, ctx.you, ctx.read(), gaps);
                        for (a, after) in payments(s, &srcs, &action, None, None, gaps) {
                            out.push(Move {
                                action: a,
                                applied: Some(after),
                                free: false,
                            });
                        }
                    }
                    Err(_) => {}
                }
            }
        }
    }
    let _ = payment_mut;
    out
}
