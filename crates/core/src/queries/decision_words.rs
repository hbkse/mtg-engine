//! Decisions in words: what the pending decision is
//! ([`pending_description`](super::pending_description), rule 608.2d's
//! choices and every other decision), and the labels of its options
//! (`queries::choice_labels`).
//!
//! The words address the deciding player ("you", "your opponent"). They
//! name only what that player may see: the decision's source, spells and
//! abilities on the stack, targets, and the permanents involved — never the
//! candidates of a choice among hidden cards, which a client shows from the
//! decision. For anyone else they are written from that viewer's view of
//! the game ([`pending_description_for`](super::pending_description_for)).
//!
//! Every word is a message of the catalog (`i18n`, `en/decisions.ftl`);
//! card names, ability text and subtypes are the cards' own words (`i18n::card_name`, `card_text`,
//! `subtype`).

use super::describe::{
    HowMany, and_list, capitalized, counters_in_words, describe_counted, describe_quality_a,
    describe_resolution_cost, or_list, with_article,
};
use crate::ability::Keyword;
use crate::effect::{CardDestination, PlayUntil, RestDestination};
use crate::engine::resolve::choices::{IfAble, cast_if_able};
use crate::i18n::{self, Arg, tr};
use crate::ids::{ObjectId, PlayerId};
use crate::stack::StackSource;
use crate::state::{Decision, DecisionDescription, EffectChoice, GameState, ObjectNote, Wanted};
use crate::target::{ControllerFilter, FilterZone, ObjectFilter, Predicate, Target};
use crate::walk::{Visitor, Walk};
use crate::zone::Zone;

/// The pending decision in words, for the player making it; `None` when no
/// decision is pending.
pub(crate) fn describe(state: &GameState) -> Option<DecisionDescription> {
    let decision = state.pending.as_ref()?;
    let mut out = Prompt::new(state, decision.player());
    decision_words(&mut out, decision);
    Some(DecisionDescription {
        source: out.source,
        text: out.prompt,
        detail: out.detail,
        notes: out.notes,
    })
}

/// Rule 704.5j: the legends to choose from have the same name and usually
/// the same face. What each one was before the action that brought the rule
/// up tells them apart, and whether it's tapped.
fn legend_notes(state: &GameState, player: PlayerId, legends: &[ObjectId]) -> Vec<ObjectNote> {
    let Some(from) = state.under_way.as_ref().and_then(|u| u.from.as_deref()) else {
        return vec![];
    };
    // Its card table is the asking state's (`ActionUnderWay::from`).
    let before = GameState {
        card_table: state.card_table.clone(),
        ..from.clone()
    };
    legends
        .iter()
        .filter_map(|&id| {
            let now = state.object(id)?;
            let was = before
                .object(id)
                .filter(|_| before.battlefield.contains(&id));
            let same_name = || {
                before
                    .characteristics(id)
                    .zip(state.characteristics(id))
                    .is_some_and(|(was, is)| was.shares_name_with(&is))
            };
            let text = match was {
                None => tr!("decision-note-just-entered"),
                Some(was) if was.controller != player => tr!("decision-note-just-gained-control"),
                Some(_) if !same_name() => {
                    tr!("decision-note-just-became", name = state.name_arg(id))
                }
                Some(_) => tr!("decision-note-was-there"),
            };
            let text = if now.tapped {
                tr!("decision-note-tapped", note = text)
            } else {
                text
            };
            Some(ObjectNote { object: id, text })
        })
        .collect()
}

/// The labels of the pending decision's options: for a decision answered
/// with `ChooseOption`, label `i` is option `i`'s; for one answered with
/// `ChooseName` among listed names, the names in words (answered with the
/// name the decision lists). Empty when its options are objects, cards,
/// players, numbers or targets the decision lists itself.
pub(crate) fn labels(state: &GameState) -> Vec<String> {
    labelled(state).0
}

/// The order a client shows `labels` in: the option numbers, in the order
/// the decision's words list them (the affirmative answer of a yes/no
/// first: "Yes", "Skip it", "Pay 2 life", while option 1 stays the yes).
/// The identity when the labels are listed in option order.
pub(crate) fn order(state: &GameState) -> Vec<usize> {
    labelled(state).1
}

/// `labels` and `order` together.
fn labelled(state: &GameState) -> (Vec<String>, Vec<usize>) {
    let Some(decision) = state.pending.as_ref() else {
        return (vec![], vec![]);
    };
    let mut out = Prompt::new(state, decision.player());
    decision_words(&mut out, decision);
    // The options in the order they were written, each once.
    let mut written: Vec<(usize, String)> = vec![];
    for (option, label) in &out.options {
        if !written.iter().any(|(o, _)| o == option) {
            written.push((*option, label.clone()));
        }
    }
    let mut options = written.clone();
    options.sort_by_key(|(i, _)| *i);
    // Only a full run of options from 0 is labelled; the order leaves out
    // those the decision refuses (`Prompt::refused`).
    if !options.is_empty() && options.iter().enumerate().all(|(i, (o, _))| i == *o) {
        let order = written
            .into_iter()
            .map(|(o, _)| o)
            .filter(|o| !out.refused.contains(o))
            .collect();
        return (options.into_iter().map(|(_, l)| l).collect(), order);
    }
    if !options.is_empty() {
        return (vec![], vec![]);
    }
    let order = (0..out.names.len()).collect();
    (out.names, order)
}

/// A description being written.
struct Prompt<'a> {
    state: &'a GameState,
    player: PlayerId,
    source: Option<String>,
    prompt: String,
    detail: Option<String>,
    notes: Vec<ObjectNote>,
    /// `ChooseOption` answers with their labels, in the order written.
    options: Vec<(usize, String)>,
    /// The labels of the names a `ChooseName` answer may give, in order.
    names: Vec<String>,
    /// Options labelled (so the labels stay a full run from 0) but not
    /// offered: the decision refuses them now.
    refused: Vec<usize>,
}

impl<'a> Prompt<'a> {
    fn new(state: &'a GameState, player: PlayerId) -> Self {
        Prompt {
            state,
            player,
            source: None,
            prompt: String::new(),
            detail: None,
            notes: vec![],
            options: vec![],
            names: vec![],
            refused: vec![],
        }
    }

    fn ask(&mut self, prompt: String) {
        self.prompt = prompt;
    }

    fn detail(&mut self, detail: String) {
        self.detail = Some(detail);
    }

    fn option(&mut self, label: String, option: usize) {
        self.options.push((option, label));
    }

    /// An option labelled but left out of the order: one the decision
    /// refuses now.
    fn refuse(&mut self, option: usize) {
        self.refused.push(option);
    }

    /// A yes/no: option 1 is yes, option 0 no; yes is written first, so a
    /// client shows it first (`order`).
    fn yes_no(&mut self, yes: String, no: String) {
        self.option(yes, 1);
        self.option(no, 0);
    }

    /// A name the decision lists, answered with `ChooseName`, as its label.
    fn name_answer(&mut self, label: String) {
        self.names.push(label);
    }

    /// The player in words, to the deciding player: "you", "your
    /// opponent" (two players), or their name.
    fn who(&self, p: PlayerId) -> String {
        if p == self.player {
            tr!("player-you")
        } else if self.state.players.len() == 2 {
            tr!("player-your-opponent")
        } else {
            let name = self
                .state
                .players
                .iter()
                .find(|x| x.id == p)
                .map_or_else(|| p.to_string(), |x| crate::i18n::player_name(&x.name));
            tr!("decision-player-named", name = name)
        }
    }

    /// "your", "your opponent's", "Alice's".
    fn whose(&self, p: PlayerId) -> String {
        if p == self.player {
            tr!("decision-whose-you")
        } else {
            tr!("decision-whose-player", player = self.who(p))
        }
    }

    /// An object's name, or `fallback` when the state doesn't show it (a
    /// hidden card in a player's view of the game).
    fn name(&self, id: ObjectId, fallback: fn() -> String) -> String {
        let name = self.state.name_of(id);
        let hidden = self.state.object(id).is_some_and(|o| o.card.unknown);
        if hidden || name.trim().is_empty() || name == id.to_string() {
            fallback()
        } else {
            i18n::card_name(&name)
        }
    }

    /// A target in words: the object's name, or the player.
    fn target(&self, t: &Target) -> Option<String> {
        match t {
            Target::Object(id) => Some(self.name(*id, || tr!("decision-fallback-object"))),
            Target::Player(p) => Some(self.who(*p)),
            Target::Unchosen => None,
        }
    }

    /// `n` of what the text calls the `candidates` ("a creature", "2 basic
    /// land cards in your graveyard"), to the player deciding; when it
    /// isn't known, of what they are ("a permanent", "2 cards").
    fn counted(&self, wanted: &Option<Wanted>, candidates: &[ObjectId], n: HowMany) -> String {
        let (filter, cards) = self.addressed(wanted, candidates);
        describe_counted(&filter, n, cards)
    }

    /// `counted` for cards whose zone the words around it say, or needn't
    /// ("a basic land card" of a library searched).
    fn counted_cards(&self, wanted: &Option<Wanted>, n: HowMany) -> String {
        describe_counted(&self.addressed(wanted, &[]).0, n, true)
    }

    /// `counted` for permanents to sacrifice, which the player controls,
    /// whether the text says so or not (rule 701.21a).
    fn counted_to_sacrifice(&self, wanted: &Option<Wanted>, n: HowMany) -> String {
        let (mut filter, _) = self.addressed(wanted, &[]);
        filter.zone = FilterZone::Battlefield;
        filter
            .all
            .retain(|p| *p != Predicate::Controller(ControllerFilter::You));
        describe_counted(&filter, n, false)
    }

    /// What the text calls what it asks for, with "you" the player deciding
    /// (rule 109.5).
    fn said(&self, wanted: &Option<Wanted>) -> ObjectFilter {
        let Some(wanted) = wanted else {
            return ObjectFilter::in_zone(FilterZone::Any);
        };
        let mut filter = wanted.filter.clone();
        filter.walk(&mut Addressed {
            you: wanted.you,
            to: self.player,
        });
        filter
    }

    /// `said`, and, when it doesn't say what kind of object they are,
    /// as what they are. Whether that's cards, whose zone it doesn't say
    /// either.
    fn addressed(&self, wanted: &Option<Wanted>, candidates: &[ObjectId]) -> (ObjectFilter, bool) {
        let mut filter = self.said(wanted);
        // Alternatives each say their own ("permanents you control and/or
        // cards in exile").
        let said_by_each = filter.all.iter().any(|p| {
            matches!(p, Predicate::AnyOf(each) if each.iter().all(|f| f.zone != FilterZone::Any))
                // Rule 609.7a: "a source".
                || *p == Predicate::ChoosableDamageSource
        });
        if filter.zone != FilterZone::Any || said_by_each {
            return (filter, false);
        }
        let zones: Vec<Option<Zone>> = candidates
            .iter()
            .map(|id| self.state.object(*id).map(|o| o.zone))
            .collect();
        let all_in = |zone| !zones.is_empty() && zones.iter().all(|z| *z == Some(zone));
        let any_in = |zone| zones.contains(&Some(zone));
        if all_in(Zone::Battlefield) {
            filter.zone = FilterZone::Battlefield;
        } else if all_in(Zone::Stack) {
            filter.zone = FilterZone::Stack;
        } else if !any_in(Zone::Battlefield) && !any_in(Zone::Stack) {
            filter.zone = FilterZone::Exile;
            return (filter, true);
        }
        (filter, false)
    }

    /// The resolving spell or ability's source, as the decision's source.
    fn resolving_source(&mut self) {
        if let Some(p) = &self.state.paused_resolution {
            self.source = Some(self.name(p.ctx.source, || tr!("decision-fallback-card")));
        }
    }
}

/// Rule 109.5: a description written for one player ("a creature you
/// control"), put to another ("a creature an opponent controls").
struct Addressed {
    /// "You" as it's written.
    you: PlayerId,
    /// The player reading it.
    to: PlayerId,
}

impl Visitor for Addressed {
    fn whose(&mut self, whose: &mut ControllerFilter) -> bool {
        let is_reader = match whose {
            ControllerFilter::You => self.you == self.to,
            ControllerFilter::Opponent => self.you != self.to,
            ControllerFilter::Specific(player) => *player == self.to,
            _ => return false,
        };
        *whose = if is_reader {
            ControllerFilter::You
        } else {
            ControllerFilter::Opponent
        };
        false
    }
}

/// What a cost paid as an effect resolves asks to be sacrificed, in words
/// ("a creature", "2 lands").
pub(super) fn to_sacrifice(
    state: &GameState,
    player: PlayerId,
    wanted: &Option<Wanted>,
    count: usize,
) -> String {
    Prompt::new(state, player).counted_to_sacrifice(wanted, HowMany::Exactly(count))
}

/// "a card", "2 cards".
pub(super) fn cards(count: usize) -> String {
    tr!("decision-count-cards", count = count)
}

/// Rule 608.2d: `objects` with the requirements on the chosen objects as a
/// whole ("2 cards with different names", "cards with total mana value 6
/// or less").
fn with_together(objects: String, together: &[crate::target::Together]) -> String {
    use crate::target::Together as T;
    together.iter().fold(objects, |objects, t| match t {
        // "At most / at least N": the count asked already says it.
        T::AtMost(_) | T::AtLeast(_) => objects,
        T::TotalManaValueAtMost(_)
        | T::TotalManaValueAtLeast(_)
        | T::TotalPowerAtMost(_)
        | T::TotalPowerAtLeast(_) => tr!(
            "decision-objects-with",
            objects = objects,
            requirement = super::describe::describe_together(t)
        ),
        T::Share(_)
        | T::ShareNo(_)
        | T::DifferentNames
        | T::ManaSymbolsAtLeast { .. }
        | T::CardTypesAtLeast(_)
        | T::EachMatchesADifferent(_)
        | T::DifferentPowers
        | T::EqualToughness
        | T::DifferentManaValues
        | T::SameOwner
        | T::EachSharesANameWithADifferent(_)
        | T::OnePerCardTypeAmongEvents { .. } => tr!(
            "decision-objects-that",
            objects = objects,
            requirement = super::describe::describe_together(t)
        ),
    })
}

/// A position from the top of a library ("on top", "second from the top").
fn position(n: u32) -> String {
    match n {
        1 => tr!("decision-position-top"),
        2 => tr!("decision-position-second"),
        3 => tr!("decision-position-third"),
        n => tr!("decision-position-nth", position = n),
    }
}

/// Where chosen cards go, after "put them" ("into your hand").
fn destination(d: &CardDestination) -> String {
    use CardDestination as D;
    match d {
        D::Hand => tr!("decision-destination-hand"),
        D::Battlefield => tr!("decision-destination-battlefield"),
        D::BattlefieldTapped => tr!("decision-destination-battlefield-tapped"),
        D::Graveyard => tr!("decision-destination-graveyard"),
        D::Exile | D::ExileWithSource => tr!("decision-destination-exile"),
        D::TopOfLibrary => tr!("decision-destination-top-of-library"),
        D::BottomOfLibraryAnyOrder => tr!("decision-destination-bottom-of-library-any-order"),
        D::ExileFaceDown | D::Hideaway => tr!("decision-destination-exile-face-down"),
        D::BattlefieldFaceDown(_) => tr!("decision-destination-battlefield-face-down"),
        D::BattlefieldAttachedToSource => tr!("decision-destination-battlefield-attached"),
        D::Stay => tr!("decision-destination-stay"),
        // Rule 406.3: turned face up where they are.
        D::FaceUp => tr!("decision-destination-face-up"),
    }
}

/// "A sorcery spell from your graveyard": what one of `card` and `or` may be
/// cast as now, and where they all are.
fn one_of_the_spells(state: &GameState, card: ObjectId, or: &[ObjectId]) -> String {
    let terms = state
        .play_permissions
        .iter()
        .find(|p| p.card == card && p.while_resolving);
    let any = ObjectFilter::in_zone(FilterZone::Stack);
    let spell = terms.and_then(|p| p.spells.as_ref()).unwrap_or(&any);
    let mut what = describe_counted(spell, HowMany::Exactly(1), true);
    if let Some(value) = terms.and_then(|p| p.spell_max_mana_value) {
        what = tr!("filter-mana-value-at-most", noun = what, value = value);
    }
    let zone = |id: &ObjectId| state.object(*id).map(|o| o.zone);
    let first = zone(&card);
    let player = terms.map(|p| p.player);
    match first.filter(|_| or.iter().all(|id| zone(id) == first)) {
        Some(Zone::Hand(p)) if Some(p) == player => {
            tr!("decision-a-spell-from-your-hand", what = what)
        }
        Some(Zone::Graveyard(p)) if Some(p) == player => {
            tr!("decision-a-spell-from-your-graveyard", what = what)
        }
        _ => tr!("decision-a-spell-from-among-the-cards", what = what),
    }
}

/// Whether the resolving instruction after this one returns `card` to its
/// owner's hand (discover, rule 701.57a: "cast it ... If you don't, put
/// that card into your hand").
fn next_puts_into_hand(state: &GameState, card: ObjectId) -> bool {
    use crate::effect::{Effect, Objects};
    use crate::target::Predicate;
    matches!(
        state.paused_resolution.as_ref().and_then(|p| p.remaining.first()),
        Some(Effect::ReturnToHand(Objects::Matching(f)))
            if f.all.iter().any(|p| matches!(p, Predicate::ObjectIn(ids) if ids.contains(&card)))
    )
}

/// Where the cards not chosen go ("The rest are exiled."); `None` when
/// they stay where they are.
fn rest_destination(r: &RestDestination) -> Option<String> {
    use RestDestination as R;
    match r {
        R::ShuffleLibrary => Some(tr!("decision-rest-shuffle-library")),
        R::Stay => None,
        R::BottomOfLibraryRandomOrder => Some(tr!("decision-rest-bottom-random")),
        R::Graveyard => Some(tr!("decision-rest-graveyard")),
        R::Exile => Some(tr!("decision-rest-exile")),
        R::Hand => Some(tr!("decision-rest-hand")),
        R::BottomOfLibraryAnyOrder => Some(tr!("decision-rest-bottom-any")),
    }
}

/// How long a permission to play lasts, in words.
fn play_until(u: &PlayUntil) -> String {
    use PlayUntil as U;
    match u {
        U::EndOfTurn => tr!("decision-until-end-of-turn"),
        U::EndOfYourNextTurn => tr!("decision-until-end-of-your-next-turn"),
        U::DuringYourNextTurn => tr!("decision-until-during-your-next-turn"),
        U::WhileExiled => tr!("decision-until-while-exiled"),
        U::WhileYouControlSource => tr!("decision-until-while-you-control-source"),
        U::WhileSourceOnBattlefield => tr!("decision-until-while-source-on-battlefield"),
        U::UntilSourceExilesAnother => tr!("decision-until-source-exiles-another"),
        U::YourNextEndStep => tr!("decision-until-your-next-end-step"),
        U::ThatPlayersNextEndStep => tr!("decision-until-that-players-next-end-step"),
        U::YourNextUpkeep => tr!("decision-until-your-next-upkeep"),
        U::YourNextTurn => tr!("decision-until-your-next-turn"),
        U::EndOfCombatOnYourNextTurn => tr!("decision-until-end-of-combat-on-your-next-turn"),
    }
}

/// A type of mana in words ("red", "colorless").
fn mana_type_word(mana: crate::mana::ManaType) -> String {
    use crate::mana::ManaType;
    match mana {
        ManaType::White => tr!("color-white"),
        ManaType::Blue => tr!("color-blue"),
        ManaType::Black => tr!("color-black"),
        ManaType::Red => tr!("color-red"),
        ManaType::Green => tr!("color-green"),
        ManaType::Colorless => tr!("color-colorless"),
    }
}

/// The color options' labels ("White", ...), label `i` for `Color::ALL[i]`.
fn color_options(out: &mut Prompt) {
    for (i, c) in crate::mana::Color::ALL.iter().enumerate() {
        out.option(capitalized(&c.to_string()), i);
    }
}

/// A name a decision lists (a creature type, a basic land type, a card
/// type) in words, for its label.
fn listed_name(kind: Option<&crate::ability::EnterChoiceKind>, name: &str) -> String {
    use crate::ability::EnterChoiceKind as K;
    if matches!(kind, Some(K::CardType))
        && let Some(t) = crate::card::CardType::ALL
            .iter()
            .find(|t| format!("{t:?}") == name)
    {
        return capitalized(&super::describe::card_type_name(*t, 1));
    }
    i18n::subtype(name)
}

/// The decision's words. Every decision is listed (no `_` arm), so a new
/// one fails to compile here until someone words it.
fn decision_words(out: &mut Prompt, decision: &Decision) {
    use Decision as D;
    match decision {
        // Rule 103.5. Answered with `KeepHand` or `Mulligan`, which a
        // client offers itself.
        D::Mulligan { .. } => out.ask(tr!("decision-mulligan")),
        // Rule 103.5: after keeping a hand following mulligans.
        D::PutOnBottom { count, .. } => {
            out.ask(tr!("decision-put-on-bottom", cards = cards(*count)));
            out.detail(tr!("decision-put-on-bottom-detail"));
        }
        // Rule 508.1.
        D::DeclareAttackers { .. } => out.ask(tr!("decision-declare-attackers")),
        // Rule 509.1.
        D::DeclareBlockers {
            player,
            defending,
            proposed,
        } => {
            if let Some(defending) = defending {
                // Rule 509.1: an effect has this player choose the blocks.
                out.ask(tr!(
                    "decision-declare-blockers-for",
                    player = out.whose(*defending)
                ));
                out.detail(tr!("decision-declare-blockers-for-detail"));
            } else if !proposed.is_empty() {
                // Rules 509.1d-f: the cost of blocks another player chose.
                let declarer = crate::engine::turn::blocker_decision(out.state, *player);
                out.ask(tr!("decision-pay-cost-to-block"));
                out.detail(capitalized(&tr!(
                    "decision-pay-cost-to-block-detail",
                    player = out.who(declarer.player())
                )));
            } else {
                out.ask(tr!("decision-declare-blockers"));
            }
        }
        // Rules 510.1c-d / 702.19b.
        D::AssignCombatDamage {
            attacker,
            amount,
            trample_to,
            as_though_unblocked,
            divided_among,
            undivided,
            over_planeswalker,
            player,
            blockers,
            ..
        } => {
            let name = out.name(*attacker, || tr!("decision-fallback-creature"));
            out.source = Some(name.clone());
            out.ask(tr!(
                "decision-assign-combat-damage",
                creature = name,
                amount = *amount
            ));
            let trample = trample_to.as_ref().and_then(|t| out.target(t));
            let unblocked = as_though_unblocked.as_ref().and_then(|t| out.target(t));
            let divided = divided_among
                .iter()
                .find(|t| matches!(t, Target::Player(_)))
                .and_then(|t| out.target(t));
            let detail = match (trample, unblocked) {
                // Rule 510.1b, with an exception to it.
                (Some(defender), _) if *undivided => tr!(
                    "decision-assign-combat-damage-detail-one-creature",
                    defender = defender
                ),
                _ if let Some(player) = divided => {
                    tr!(
                        "decision-assign-combat-damage-detail-divided",
                        player = player
                    )
                }
                (None, None) => tr!("decision-assign-combat-damage-detail"),
                (Some(trample), None) => tr!(
                    "decision-assign-combat-damage-detail-trample",
                    trample = trample
                ),
                (None, Some(unblocked)) => tr!(
                    "decision-assign-combat-damage-detail-unblocked",
                    unblocked = unblocked
                ),
                (Some(trample), Some(unblocked)) => tr!(
                    "decision-assign-combat-damage-detail-trample-unblocked",
                    trample = trample,
                    unblocked = unblocked
                ),
            };
            // Rule 702.19c.
            let over = over_planeswalker
                .and_then(|(first, player)| Some((first, out.target(&player)?)))
                .zip(trample_to.as_ref().and_then(|t| out.target(t)));
            let detail = match over {
                Some(((first, player), planeswalker)) if blockers.is_empty() => tr!(
                    "decision-assign-combat-damage-detail-unblocked-over-planeswalker",
                    planeswalker = planeswalker,
                    loyalty = first,
                    player = player
                ),
                Some(((first, player), planeswalker)) => tr!(
                    "decision-assign-combat-damage-detail-over-planeswalker",
                    detail = detail,
                    planeswalker = planeswalker,
                    loyalty = first,
                    player = player
                ),
                None => detail,
            };
            // Rules 702.22j-k: why a player assigns the other's.
            let others = out
                .state
                .object(*attacker)
                .is_some_and(|o| o.controller != *player);
            let banding = crate::mechanics::banding::damage_chooser(out.state, *attacker);
            out.detail(if others && banding == Some(*player) {
                tr!(
                    "decision-assign-combat-damage-detail-banding",
                    detail = detail
                )
            } else {
                detail
            });
        }
        // Rule 514.1.
        D::Discard { count, .. } => {
            out.ask(tr!("decision-discard", cards = cards(*count)));
            out.detail(tr!("decision-discard-hand-size"));
        }
        // Rules 614.1a / 616.1.
        D::OptionalReplacement { name, instead, .. } => {
            let card = i18n::card_name(name);
            out.source = Some(card.clone());
            out.ask(tr!(
                "decision-optional-replacement",
                card = Arg::name(name),
                instead = describe_instead(instead)
            ));
            out.detail(tr!("decision-apply-replacement-detail"));
            out.yes_no(tr!("decision-label-yes"), tr!("decision-label-no"));
        }
        // Rules 614.1a / 614.9.
        D::OptionalRedirection {
            source,
            target,
            amount,
            to,
            ..
        } => {
            let source = out.name(*source, || tr!("decision-fallback-permanent"));
            out.source = Some(source.clone());
            let fallback = || tr!("decision-fallback-object");
            let recipient = out.target(target).unwrap_or_else(fallback);
            let to = out.target(to).unwrap_or_else(fallback);
            out.ask(tr!(
                "decision-optional-redirection",
                source = source,
                amount = *amount,
                recipient = recipient,
                to = to
            ));
            out.detail(tr!("decision-apply-replacement-detail"));
            out.yes_no(tr!("decision-label-yes"), tr!("decision-label-no"));
        }
        // Rule 401.4.
        D::OrderLibraryCards { bottom, .. } => {
            out.ask(if *bottom {
                tr!("decision-order-cards-bottom")
            } else {
                tr!("decision-order-cards-top")
            });
            out.detail(tr!("decision-order-cards-detail"));
        }
        // Rule 404.3.
        D::OrderGraveyardCards { .. } => {
            out.ask(tr!("decision-order-cards-graveyard"));
            out.detail(tr!("decision-order-cards-detail"));
        }
        // Rule 704.5j.
        D::DivideBlockers { .. } => {
            out.ask(tr!("decision-divide-blockers"));
            out.detail(tr!("decision-divide-blockers-detail"));
        }
        D::ChooseAttackers { .. } => out.ask(tr!("decision-choose-attackers")),
        D::LegendRule {
            player,
            name,
            candidates,
            ..
        } => {
            out.ask(tr!("decision-legend-rule", name = Arg::name(name)));
            out.detail(tr!("decision-legend-rule-detail"));
            out.notes = legend_notes(out.state, *player, candidates);
        }
        // Rule 608.2d.
        D::EffectChoice { choice, .. } => {
            out.resolving_source();
            effect_choice_words(out, choice);
        }
        // Rules 614.1a / 608.2d: the replacement effect's source.
        D::ReplacementEffectChoice { source, choice, .. } => {
            out.source = Some(out.name(*source, || tr!("decision-fallback-card")));
            effect_choice_words(out, choice);
        }
        // Rules 601.2c / 700.2e.
        D::TriggerTargets {
            source_name,
            spell: Some(_),
            ..
        } => {
            out.source = Some(i18n::card_name(source_name));
            out.ask(tr!(
                "decision-spell-targets",
                spell = Arg::name(source_name)
            ));
        }
        // Rule 603.3d.
        D::TriggerTargets { source_name, .. } => {
            out.source = Some(i18n::card_name(source_name));
            out.ask(tr!(
                "decision-trigger-targets",
                source = Arg::name(source_name)
            ));
            if let Some(text) = out
                .state
                .pending_triggers
                .first()
                .and_then(|t| t.text.as_deref())
            {
                out.detail(i18n::card_text(text));
            }
        }
        // Rules 700.2 / 700.2b / 603.3c.
        D::TriggerMode {
            source_name,
            choose_none,
            available,
            ..
        } => {
            out.source = Some(i18n::card_name(source_name));
            out.ask(tr!(
                "decision-trigger-mode",
                source = Arg::name(source_name)
            ));
            if let Some(text) = out
                .state
                .pending_triggers
                .first()
                .and_then(|t| t.text.as_deref())
            {
                out.detail(i18n::card_text(text));
            }
            if let Some(t) = out.state.pending_triggers.first() {
                let labels =
                    super::abilities::mode_labels(out.state, t.source, t.text.as_deref(), &t.modes);
                for &m in available {
                    if let Some(label) = labels.get(m) {
                        out.option(label.clone(), m);
                    }
                }
            }
            if let Some(n) = choose_none {
                out.option(tr!("decision-label-no-more-modes"), *n);
            }
        }
        // Rule 614.12a.
        D::EnterChoice {
            object,
            kind,
            options,
            looked,
            ..
        } => {
            let name = out.name(*object, || tr!("decision-fallback-the-permanent"));
            out.source = Some(name.clone());
            enter_choice_words(out, *object, &name, kind, options);
            if !looked.is_empty() {
                out.detail(tr!("decision-look-at-hand-first"));
            }
            for o in options {
                out.name_answer(listed_name(Some(kind), o));
            }
        }
        // Rules 614.1c / 707.5. Choosing nothing declines.
        D::EnterAsCopy {
            object,
            candidates,
            wanted,
            ..
        } => {
            let what = out.counted(wanted, candidates, HowMany::Exactly(1));
            let name = out.name(*object, || tr!("decision-fallback-the-permanent"));
            out.source = Some(name.clone());
            // Rule 708.11: the choice made as it's turned face up.
            let turning = out
                .state
                .entering
                .iter()
                .any(|e| e.object == *object && e.turning_face_up.is_some());
            if turning {
                out.ask(tr!(
                    "decision-face-up-as-copy",
                    what = what,
                    permanent = name
                ));
                out.detail(tr!("decision-face-up-as-copy-detail"));
            } else {
                out.ask(tr!("decision-enter-as-copy", what = what, permanent = name));
                out.detail(tr!("decision-enter-as-copy-detail"));
            }
        }
        // Rules 614.10 / 614.10b.
        D::MaySkipStep { step, source, .. } => {
            out.source = Some(out.name(*source, || tr!("decision-fallback-permanent")));
            out.ask(tr!("decision-may-skip-step", step = step.to_string()));
            out.yes_no(
                tr!("decision-label-skip-it"),
                tr!("decision-label-dont-skip-it"),
            );
        }
        // Rule 502.3.
        D::UntapStep { limits, .. } => {
            out.ask(tr!("decision-untap-step"));
            if let Some(max) = limits.iter().map(|l| l.max).min() {
                out.detail(tr!("decision-untap-step-limit", count = max));
            }
        }
        // Rules 614.10 / 614.10b.
        D::MaySkipTurn { source, .. } => {
            out.source = Some(out.name(*source, || tr!("decision-fallback-permanent")));
            out.ask(tr!("decision-may-skip-turn"));
            out.yes_no(
                tr!("decision-label-skip-it"),
                tr!("decision-label-dont-skip-it"),
            );
        }
        // Rule 614.12a.
        D::EnterChooseObject {
            object,
            optional,
            count,
            any_number,
            becoming_attached,
            candidates,
            wanted,
            ..
        } => {
            let name = out.name(*object, || tr!("decision-fallback-the-permanent"));
            out.source = Some(name.clone());
            // Rules 701.3a / 107.1c.
            let how_many = if *any_number {
                HowMany::Several
            } else {
                HowMany::Exactly(*count as usize)
            };
            let what = out.counted(wanted, candidates, how_many);
            out.ask(if *becoming_attached {
                tr!(
                    "decision-attach-choose-object",
                    what = what,
                    permanent = name
                )
            } else if *any_number {
                tr!(
                    "decision-enter-choose-any-number",
                    what = what,
                    permanent = name
                )
            } else {
                tr!(
                    "decision-enter-choose-object",
                    what = what,
                    permanent = name
                )
            });
            if *optional {
                out.detail(tr!("decision-enter-choose-object-optional"));
            }
        }
        // Rule 614.13. Choosing nothing exiles nothing.
        D::EnterExiling {
            object,
            max,
            min,
            candidates,
            wanted,
            ..
        } => {
            let name = out.name(*object, || tr!("decision-fallback-the-permanent"));
            out.source = Some(name.clone());
            let what = out.counted(wanted, candidates, HowMany::Several);
            out.ask(tr!("decision-enter-exiling", what = what, permanent = name));
            out.detail(match max {
                _ if *min > 0 => tr!("decision-enter-exiling-at-least", count = *min),
                Some(n) => tr!("decision-enter-exiling-up-to", count = *n),
                None => tr!("decision-enter-exiling-any"),
            });
        }
        // Rule 702.38a. Choosing nothing reveals nothing.
        D::EnterRevealing { object, .. } => {
            let name = out.name(*object, || tr!("decision-fallback-the-permanent"));
            out.source = Some(name.clone());
            out.ask(tr!("decision-enter-revealing", permanent = name));
            out.detail(tr!("decision-enter-revealing-detail"));
        }
        // Rule 614.1a. Choosing nothing, when it's allowed, keeps it off
        // the battlefield.
        D::EnterOnlyIf {
            object,
            action,
            count,
            optional,
            wanted,
            ..
        } => {
            let name = out.name(*object, || tr!("decision-fallback-the-permanent"));
            out.source = Some(name.clone());
            let n = HowMany::Exactly(*count as usize);
            out.ask(match action {
                crate::ability::EntryAction::Sacrifice => tr!(
                    "decision-enter-only-if-sacrifice",
                    permanent = name,
                    what = out.counted_to_sacrifice(wanted, n)
                ),
                crate::ability::EntryAction::Discard => tr!(
                    "decision-enter-only-if-discard",
                    permanent = name,
                    what = out.counted_cards(wanted, n)
                ),
                crate::ability::EntryAction::ExileFromGraveyard => tr!(
                    "decision-enter-only-if-exile",
                    permanent = name,
                    what = out.counted_cards(wanted, n)
                ),
            });
            if *optional {
                out.detail(tr!("decision-enter-only-if-optional"));
            }
        }
        // Rules 614.13 / 702.82a. Choosing nothing sacrifices nothing.
        D::EnterSacrificing { object, wanted, .. } => {
            let name = out.name(*object, || tr!("decision-fallback-the-permanent"));
            out.source = Some(name.clone());
            let what = out.counted_to_sacrifice(wanted, HowMany::Several);
            out.ask(tr!(
                "decision-enter-sacrificing",
                what = what,
                permanent = name
            ));
            out.detail(tr!("decision-enter-sacrificing-detail"));
        }
        // Rules 614.12a / 310.9a.
        D::ChoosePlayer {
            object,
            candidates,
            chosen_player,
            protector,
            ..
        } => {
            let name = out.name(*object, || tr!("decision-fallback-the-permanent"));
            out.source = Some(name.clone());
            out.ask(if *protector {
                tr!("decision-choose-protector", permanent = name)
            } else if *chosen_player {
                tr!("decision-choose-player-for", permanent = name)
            } else {
                tr!("decision-choose-opponent-hand")
            });
            for (i, p) in candidates.iter().enumerate() {
                let label = capitalized(&out.who(*p));
                out.option(label, i);
            }
        }
        // Rule 303.4f.
        D::ChooseEnchanted { object, .. } => {
            let name = out.name(*object, || tr!("decision-fallback-aura"));
            out.source = Some(name.clone());
            out.ask(tr!("decision-choose-enchanted", aura = name));
            out.detail(tr!("decision-choose-enchanted-detail"));
        }
        // Rule 702.94a.
        D::Miracle {
            card,
            cost,
            other_cost,
            ..
        } => {
            let name = out.name(*card, || tr!("decision-fallback-the-card"));
            out.source = Some(name.clone());
            out.ask(tr!("decision-miracle", card = name));
            let costs: Vec<_> = [cost].into_iter().chain(other_cost).cloned().collect();
            let cost = crate::mechanics::miracle::in_words(&costs);
            out.detail(tr!("decision-miracle-detail", cost = cost));
            out.yes_no(
                tr!("decision-label-reveal-it"),
                tr!("decision-label-dont-reveal-it"),
            );
        }
        // Rule 121.9.
        D::RevealDrawn { card, source, .. } => {
            out.source = Some(out.name(*source, || tr!("decision-fallback-the-card")));
            let name = out.name(*card, || tr!("decision-fallback-the-card"));
            out.ask(tr!("decision-reveal-drawn", card = name));
            out.yes_no(
                tr!("decision-label-reveal-it"),
                tr!("decision-label-dont-reveal-it"),
            );
        }
        // Rule 702.132a.
        D::Assist {
            caster,
            spell,
            generic,
            ..
        } => {
            let name = out.name(*spell, || tr!("decision-fallback-spell"));
            out.source = Some(name.clone());
            out.ask(tr!("decision-assist", spell = name));
            out.detail(capitalized(&tr!(
                "decision-assist-detail",
                player = out.who(*caster),
                mana = format!("{{{generic}}}")
            )));
        }
        D::PayAssisted { spell, mana, .. } => {
            let name = out.name(*spell, || tr!("decision-fallback-spell"));
            out.source = Some(name.clone());
            out.ask(tr!(
                "decision-pay-assisted",
                spell = name,
                mana = mana.to_string()
            ));
            out.detail(tr!("decision-pay-assisted-detail"));
        }
        // Rule 700.2e.
        D::ChooseSpellMode {
            caster,
            spell,
            available,
            ..
        } => {
            let name = out.name(*spell, || tr!("decision-fallback-spell"));
            out.source = Some(name.clone());
            out.ask(tr!("decision-choose-spell-mode", spell = name));
            out.detail(capitalized(&tr!(
                "decision-choose-spell-mode-detail",
                player = out.who(*caster)
            )));
            if let Some(modes) = out
                .state
                .object(*spell)
                .and_then(|o| o.card.spell_ability().map(|s| s.modes.clone()))
            {
                let labels = super::abilities::mode_labels(out.state, *spell, None, &modes);
                for &m in available {
                    if let Some(label) = labels.get(m) {
                        out.option(label.clone(), m);
                    }
                }
            }
        }
        // Rules 605.3a / 106.4: "that player adds one mana of any color
        // they choose".
        D::ChooseManaForChosenPlayer {
            activator,
            source,
            options,
            ..
        } => {
            let name = out.name(*source, || tr!("decision-fallback-the-permanent"));
            out.source = Some(name.clone());
            out.ask(tr!("decision-choose-mana-for-chosen-player", source = name));
            out.detail(capitalized(&tr!(
                "decision-choose-mana-for-chosen-player-detail",
                player = out.who(*activator)
            )));
            for (i, mana) in options.iter().enumerate() {
                out.option(capitalized(&mana_type_word(*mana)), i);
            }
        }
        // Rule 702.158c.
        D::ChooseSector { object, .. } => {
            let name = out.name(*object, || tr!("decision-fallback-creature"));
            out.source = Some(name.clone());
            out.ask(tr!("decision-choose-sector", creature = name));
            for (i, sector) in crate::mechanics::sector::Sector::ALL.iter().enumerate() {
                out.option(tr!("decision-label-sector", sector = sector.key()), i);
            }
        }
        // Rules 706.2, 706.6, 706.8b.
        D::DiceRolled {
            player,
            roller,
            results,
            options,
            ..
        } => {
            use crate::mechanics::dice::RollOption as R;
            let rolled = results
                .iter()
                .map(|n| n.to_string())
                .collect::<Vec<_>>()
                .join(", ");
            let stored = options.iter().any(|o| matches!(o, R::Reroll { .. }));
            let ignoring = options.iter().any(|o| matches!(o, R::Ignore { .. }));
            out.ask(match (stored, ignoring) {
                (true, _) => tr!("decision-reroll-stored", results = rolled),
                (_, true) if player != roller => tr!(
                    "decision-ignore-other-players-roll",
                    player = out.who(*roller),
                    results = rolled
                ),
                (_, true) => tr!("decision-ignore-roll", results = rolled),
                _ => tr!("decision-change-roll", results = rolled),
            });
            for (i, option) in options.iter().enumerate() {
                let card = |id: &ObjectId| out.name(*id, || tr!("decision-fallback-permanent"));
                let label = match option {
                    R::Keep if stored => tr!("decision-label-reroll-no-more"),
                    R::Keep => tr!("decision-label-keep-results", count = results.len()),
                    R::Ignore { result } => tr!("decision-label-ignore-roll", result = *result),
                    R::Reroll { result } => {
                        tr!("decision-label-reroll", result = result.value)
                    }
                    R::Change { source, result, to } => tr!(
                        "decision-label-change-result",
                        card = card(source),
                        from = *result,
                        to = *to
                    ),
                    R::Exchange {
                        source,
                        result,
                        to,
                        toughness: false,
                    } => tr!(
                        "decision-label-exchange-with-power",
                        card = card(source),
                        from = *result,
                        to = *to
                    ),
                    R::Exchange {
                        source, result, to, ..
                    } => tr!(
                        "decision-label-exchange-with-toughness",
                        card = card(source),
                        from = *result,
                        to = *to
                    ),
                };
                out.option(label, i);
            }
        }
        // Rules 601.2c / 602.2b: "target ... of an opponent's choice".
        D::ChooseTargetOfOpponentsChoice {
            caster,
            source,
            candidates,
            ..
        } => {
            let name = out.name(*source, || tr!("decision-fallback-spell"));
            out.source = Some(name.clone());
            out.ask(tr!(
                "decision-choose-target-of-opponents-choice",
                source = name
            ));
            out.detail(capitalized(&tr!(
                "decision-choose-target-of-opponents-choice-detail",
                player = out.who(*caster)
            )));
            for (i, target) in candidates.iter().enumerate() {
                let label = match target {
                    crate::target::Target::Object(id) => {
                        out.name(*id, || tr!("decision-fallback-the-permanent"))
                    }
                    crate::target::Target::Player(p) => capitalized(&out.who(*p)),
                    crate::target::Target::Unchosen => continue,
                };
                out.option(label, i);
            }
        }
        // Rule 103.6. Choosing none begins with none.
        // Rule 103.6a: "if you do, exile a card from your hand".
        D::OpeningHand {
            exiling_for,
            candidates,
            ..
        } if !exiling_for.is_empty() => {
            let count: u32 = exiling_for.iter().map(|(_, n)| *n).sum();
            out.ask(tr!(
                "decision-opening-hand-exile",
                count = count.min(candidates.len() as u32),
                card = out.state.name_arg(exiling_for[0].0)
            ))
        }
        D::OpeningHand { .. } => out.ask(tr!("decision-opening-hand")),
        // Rule 615.7. The sources are the objects the decision lists.
        D::PreventionShieldChoice {
            shield,
            recipient,
            amount,
            ..
        } => {
            let recipient = out
                .target(recipient)
                .unwrap_or_else(|| tr!("decision-fallback-object"));
            // Rule 614.9: a redirection shield redirects the damage.
            if redirects(out.state, *shield) {
                out.ask(tr!(
                    "decision-redirection-shield",
                    amount = *amount,
                    recipient = recipient
                ));
                out.detail(tr!("decision-redirection-shield-detail"));
            } else {
                out.ask(tr!(
                    "decision-prevention-shield",
                    amount = *amount,
                    recipient = recipient
                ));
                out.detail(tr!("decision-prevention-shield-detail"));
            }
        }
        // Rule 615.7. The recipients are the players and permanents the
        // decision lists.
        D::ShieldRecipientChoice { shield, amount, .. } => {
            out.ask(if redirects(out.state, *shield) {
                tr!("decision-redirection-shield-recipients", amount = *amount)
            } else {
                tr!("decision-prevention-shield-recipients", amount = *amount)
            });
            out.detail(tr!("decision-shield-recipients-detail"));
        }
        // Rules 615.10 / 615.7. The recipients are the players and
        // permanents the decision lists.
        D::PreventionDivisionChoice {
            prevention,
            source,
            amount,
            ..
        } => {
            let card = out.name(*prevention, || tr!("decision-fallback-permanent"));
            out.source = Some(card.clone());
            let source = out.name(*source, || tr!("decision-fallback-source"));
            out.ask(tr!(
                "decision-prevention-division",
                amount = *amount,
                card = card,
                source = source
            ));
            out.detail(tr!("decision-prevention-division-detail"));
        }
        // Rules 615.1 / 616.1.
        D::OptionalPreventionChoice {
            prevention,
            source,
            recipient,
            damage,
            amount,
            ..
        } => {
            let card = out.name(*prevention, || tr!("decision-fallback-permanent"));
            out.source = Some(card.clone());
            let source = out.name(*source, || tr!("decision-fallback-source"));
            let recipient = out
                .target(recipient)
                .unwrap_or_else(|| tr!("decision-fallback-object"));
            out.ask(tr!(
                "decision-optional-prevention",
                amount = *amount,
                card = card,
                source = source,
                recipient = recipient
            ));
            out.detail(tr!("decision-optional-prevention-detail", damage = *damage));
            out.yes_no(
                tr!("decision-label-prevent-it"),
                tr!("decision-label-dont-prevent-it"),
            );
        }
    }
}

/// Rule 614.9: whether the shield with timestamp `shield` is a redirection
/// shield ("is dealt to [recipient] instead").
fn redirects(state: &GameState, shield: u64) -> bool {
    state.continuous_effects.iter().any(|e| {
        e.timestamp == shield
            && matches!(
                &e.kind,
                crate::state::ContinuousEffectKind::PreventionShield(sh)
                    if matches!(
                        sh.action,
                        crate::effect::ShieldAction::RedirectTo(_)
                    )
            )
    })
}

/// "As this enters, choose ..." in words.
fn enter_choice_words(
    out: &mut Prompt,
    object: ObjectId,
    name: &str,
    kind: &crate::ability::EnterChoiceKind,
    options: &[String],
) {
    use crate::ability::{Ability, EnterChoiceKind as K, StaticAbility};
    let statics: Vec<StaticAbility> = out
        .state
        .object(object)
        .map(|o| {
            o.card
                .abilities
                .iter()
                .filter_map(|a| match a {
                    Ability::Static(s) => Some(s.clone()),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default();
    match kind {
        K::CreatureType => out.ask(tr!("decision-enter-creature-type", permanent = name)),
        K::Color => {
            out.ask(tr!("decision-enter-color", permanent = name));
            color_options(out);
            // Rule 614.12a: only those listed, when they are.
            for (i, c) in crate::mana::Color::ALL.iter().enumerate() {
                if !options.is_empty() && !c.is_named_among(options) {
                    out.refuse(i);
                }
            }
        }
        // Rule 105.1: a different color from the first, which isn't
        // offered.
        K::SecondColor => {
            out.ask(tr!("decision-enter-second-color", permanent = name));
            color_options(out);
            let first = out.state.object(object).and_then(|o| o.chosen_color);
            if let Some(i) = crate::mana::Color::ALL
                .iter()
                .position(|c| Some(*c) == first)
            {
                out.refuse(i);
            }
        }
        K::CardName => out.ask(tr!("decision-enter-card-name", permanent = name)),
        K::OddOrEven => {
            out.ask(tr!("decision-enter-odd-or-even", permanent = name));
            out.option(tr!("decision-label-even"), 0);
            out.option(tr!("decision-label-odd"), 1);
        }
        K::Direction => {
            out.ask(tr!("decision-enter-direction", permanent = name));
            out.option(tr!("decision-label-left"), 0);
            out.option(tr!("decision-label-right"), 1);
        }
        K::PayAnyLife | K::PayLifeUpTo { .. } => {
            out.ask(tr!("decision-enter-pay-any-life", permanent = name))
        }
        // Rule 208.2b.
        K::Becomes { .. } => {
            out.ask(tr!("decision-enter-becomes", permanent = name));
            let options = statics.iter().find_map(|s| match s {
                StaticAbility::AsEntersBecomes { options, .. } => Some(options.clone()),
                StaticAbility::AlsoAsTurnedFaceUp(inner) => match &**inner {
                    StaticAbility::AsEntersBecomes { options, .. } => Some(options.clone()),
                    _ => None,
                },
                _ => None,
            });
            for (i, o) in options.unwrap_or_default().iter().enumerate() {
                out.option(becomes_words(o), i);
            }
        }
        K::NonlandCardName => out.ask(tr!("decision-enter-nonland-card-name", permanent = name)),
        K::LandCardName => out.ask(tr!("decision-enter-land-card-name", permanent = name)),
        K::CreatureCardName => out.ask(tr!("decision-enter-creature-card-name", permanent = name)),
        K::ArtifactCardName => out.ask(tr!("decision-enter-artifact-card-name", permanent = name)),
        K::NonbasicLandCardName => out.ask(tr!(
            "decision-enter-nonbasic-land-card-name",
            permanent = name
        )),
        K::NotBasicLandCardName | K::SecondCardName => out.ask(tr!(
            "decision-enter-not-basic-land-card-name",
            permanent = name
        )),
        K::NonartifactNonlandCardName => out.ask(tr!(
            "decision-enter-nonartifact-nonland-card-name",
            permanent = name
        )),
        K::NoncreatureNonlandCardName => out.ask(tr!(
            "decision-enter-noncreature-nonland-card-name",
            permanent = name
        )),
        K::PayLifeOrEnterTapped(life) => {
            out.ask(tr!(
                "decision-enter-pay-life-or-tapped",
                life = *life,
                permanent = name
            ));
            out.option(tr!("decision-label-pay-life", life = *life), 1);
            out.option(tr!("decision-label-enter-tapped"), 0);
        }
        K::CardType => out.ask(tr!("decision-enter-card-type", permanent = name)),
        K::BasicLandType => out.ask(tr!("decision-enter-basic-land-type", permanent = name)),
        K::LandType => out.ask(tr!("decision-enter-land-type", permanent = name)),
        K::SecondBasicLandType => out.ask(tr!(
            "decision-enter-second-basic-land-type",
            permanent = name
        )),
        K::PlaneswalkerType => out.ask(tr!("decision-enter-planeswalker-type", permanent = name)),
        // Rule 607.2d: the combinations of the abilities listed.
        K::AnchorWord
            if let Some(options) = out
                .state
                .object(object)
                .and_then(|o| o.card.abilities_to_choose()) =>
        {
            out.ask(tr!(
                "decision-enter-abilities",
                count = options.first().map_or(0, Vec::len),
                permanent = name
            ));
            for (i, abilities) in options.iter().enumerate() {
                out.option(chosen_abilities(abilities), i);
            }
        }
        // Rule 614.12c: the two words, from the card's text ("choose
        // Temur or Sultai.").
        K::AnchorWord | K::WordOfEachPlayer => {
            match out.state.object(object).and_then(|o| anchor_words(&o.card)) {
                Some((a, b)) => {
                    out.ask(tr!(
                        "decision-enter-anchor-word",
                        first = Arg::card_text(&a),
                        second = Arg::card_text(&b),
                        permanent = name
                    ));
                    out.option(i18n::card_text(&a), 0);
                    out.option(i18n::card_text(&b), 1);
                }
                None => out.ask(tr!("decision-enter-anchor-word-unknown", permanent = name)),
            }
        }
        // Rule 614.1c.
        K::MayEnterTapped => {
            out.ask(tr!("decision-enter-tapped", permanent = name));
            out.option(tr!("decision-label-yes"), 1);
            out.option(tr!("decision-label-no"), 0);
        }
        // Rule 701.4a.
        K::BeholdOrEnterTapped => {
            let filter = statics.iter().find_map(|s| match s {
                StaticAbility::BeholdOrEntersTapped { filter } => Some(filter),
                _ => None,
            });
            // Rule 701.20a: a card revealed from the hand.
            if let Some(f) = filter.filter(|f| crate::mechanics::behold::from_hand_only(f)) {
                out.ask(tr!(
                    "decision-enter-reveal-or-tapped",
                    quality = super::describe::describe_discarded(f, false),
                    permanent = name
                ));
                out.option(tr!("decision-label-reveal"), 1);
                out.option(tr!("decision-label-enter-tapped"), 0);
                return;
            }
            let quality = filter.map(describe_quality_a);
            out.ask(match quality {
                Some(q) => tr!(
                    "decision-enter-behold-or-tapped",
                    quality = q,
                    permanent = name
                ),
                None => tr!("decision-enter-behold-or-tapped-any", permanent = name),
            });
            out.detail(tr!("decision-enter-behold-detail"));
            out.option(tr!("decision-label-behold"), 1);
            out.option(tr!("decision-label-enter-tapped"), 0);
        }
        // Rules 614.1c / 614.12: a kind of counter among those left.
        K::Counter => {
            out.ask(tr!("decision-enter-counter", permanent = name));
            let chosen = out
                .state
                .entering
                .iter()
                .find(|e| e.object == object)
                .map(|e| e.chosen_counters.clone())
                .unwrap_or_default();
            let left = crate::engine::zones::counter_choices_left(out.state, object, &chosen);
            for (i, k) in left.iter().enumerate() {
                out.option(
                    tr!(
                        "decision-label-counter",
                        counter = super::describe::counter_name(k)
                    ),
                    i,
                );
            }
        }
        // Rule 702.104a: asked of the opponent.
        K::Tribute(n) => {
            out.ask(tr!("decision-enter-tribute", permanent = name, count = *n));
            out.option(tr!("decision-label-pay-tribute", count = *n), 1);
            out.option(tr!("decision-label-decline-tribute"), 0);
        }
        // Rule 702.136a.
        K::Riot => {
            out.ask(tr!("decision-enter-riot", permanent = name));
            out.option(tr!("decision-label-plus-one-counter"), 1);
            out.option(tr!("decision-label-haste"), 0);
        }
        // Rule 702.98a.
        K::Unleash => {
            out.ask(tr!("decision-enter-unleash", permanent = name));
            out.option(tr!("decision-label-plus-one-counter"), 1);
            out.option(tr!("decision-label-no-counter"), 0);
        }
        // Rule 508.4.
        K::AttackTarget => {
            out.ask(tr!("decision-attack-target", creature = name));
            let options =
                crate::engine::zones::attack_choice(out.state, object).unwrap_or_default();
            for (i, o) in options.iter().enumerate() {
                let label = match o {
                    crate::object::AttackTarget::Player(p) => capitalized(&out.who(*p)),
                    crate::object::AttackTarget::Planeswalker(id)
                    | crate::object::AttackTarget::Battle(id) => {
                        out.name(*id, || tr!("decision-fallback-permanent"))
                    }
                    // Never offered.
                    crate::object::AttackTarget::Nothing { .. } => continue,
                };
                out.option(label, i);
            }
        }
        K::Player => out.ask(tr!("decision-choose-player-for", permanent = name)),
        K::Opponent | K::SecretOpponent => {
            out.ask(tr!("decision-choose-opponent-for", permanent = name))
        }
        K::Number { min, max } => {
            out.ask(match max {
                Some(max) => tr!(
                    "decision-enter-number",
                    min = *min,
                    max = *max,
                    permanent = name
                ),
                None => tr!(
                    "decision-enter-number-at-least",
                    min = *min,
                    permanent = name
                ),
            });
            // Rules 702.155a-b: read ahead's chapter.
            if crate::mechanics::read_ahead::chapter_choice(out.state, object).is_some() {
                out.detail(tr!("decision-enter-read-ahead-detail"));
            }
        }
    }
}

/// An effect's choice in words. Every effect choice is listed (no `_`
/// arm), so a new one fails to compile here until someone words it.
/// Choosing none, where a choice allows it, is an answer a client words
/// itself ("choose none"); no label is served for it.
fn effect_choice_words(out: &mut Prompt, choice: &EffectChoice) {
    use EffectChoice as C;
    let player = out.player;
    match choice {
        // Rule 701.9.
        C::Discard { count, up_to, .. } => {
            out.ask(if *up_to {
                tr!("decision-discard-up-to", cards = cards(*count))
            } else {
                tr!("decision-discard", cards = cards(*count))
            });
        }
        // Rule 614.1a.
        C::DiscardToLibrary { .. } => out.ask(tr!("decision-discard-to-library")),
        // Rules 701.21a / 701.9a.
        C::SacrificeOrDiscard {
            sacrifice, discard, ..
        } => {
            let one = HowMany::Exactly(1);
            let sacrificed = out.counted_to_sacrifice(sacrifice, one);
            let discarded = out.counted_cards(discard, one);
            out.ask(if sacrifice.is_none() && discard.is_some() {
                tr!("resolution-discard-matching", what = discarded)
            } else {
                tr!(
                    "resolution-sacrifice-or-discard",
                    sacrifice = sacrificed,
                    discard = discarded
                )
            });
        }
        // Rule 701.4a.
        C::Behold { wanted, .. } => {
            let quality = out.said(wanted);
            out.ask(tr!(
                "resolution-behold",
                what = describe_quality_a(&quality)
            ));
            out.detail(tr!("decision-behold-detail"));
        }
        // Rule 701.68a.
        C::Blight { counters, .. } => {
            out.ask(tr!(
                "decision-blight",
                counters =
                    counters_in_words(*counters, &crate::object::CounterKind::MinusOneMinusOne)
            ));
            out.detail(tr!("decision-blight-detail", count = *counters));
        }
        // Rule 701.21a.
        C::Sacrifice { count, wanted, .. } => {
            out.ask(tr!(
                "decision-sacrifice",
                what = out.counted_to_sacrifice(wanted, HowMany::Exactly(*count))
            ));
        }
        // Rule 401.7.
        C::TopOrBottom {
            card,
            from_top,
            clash,
        } => {
            let owner = out.state.object(*card).map(|o| o.owner).unwrap_or(player);
            let top = position(from_top.unwrap_or(1));
            if *clash {
                // Rule 701.30c: the card revealed clashing.
                let name = out.name(*card, || tr!("decision-fallback-the-card"));
                out.ask(tr!(
                    "decision-clash-top-or-bottom",
                    card = name,
                    whose = out.whose(owner)
                ));
            } else {
                out.ask(tr!(
                    "decision-top-or-bottom",
                    position = top.clone(),
                    whose = out.whose(owner)
                ));
            }
            out.option(capitalized(&top), 0);
            out.option(tr!("decision-label-on-the-bottom"), 1);
        }
        // Rule 702.140c.
        C::MutateOver { card, creature } => {
            let card = out.name(*card, || tr!("decision-fallback-the-card"));
            let creature = out.name(*creature, || tr!("decision-fallback-creature"));
            out.ask(tr!(
                "decision-mutate-over",
                card = card,
                creature = creature
            ));
            out.option(tr!("decision-label-over"), 0);
            out.option(tr!("decision-label-under"), 1);
        }
        // Rule 107.3f.
        C::TapAnyNumber { candidates, wanted } => {
            let what = out.counted(wanted, candidates, HowMany::Several);
            out.ask(tr!("decision-tap-any-number", what = what));
        }
        // Rules 707.12 / 112.1b.
        C::CastCopy { copy, free } => {
            let name = out.name(*copy, || tr!("decision-fallback-copy"));
            out.ask(if *free {
                tr!("decision-cast-copy-free", card = name)
            } else {
                tr!("decision-cast-copy", card = name)
            });
            out.detail(tr!("decision-you-may-cast-it"));
            out.option(tr!("decision-label-dont-cast-it"), 0);
        }
        // Rule 707.12.
        C::CastOneOfCopies { paying_costs, .. } => {
            out.ask(tr!("decision-cast-one-of-copies"));
            if !paying_costs {
                out.detail(tr!("decision-without-paying-its-mana-cost"));
            }
            out.option(tr!("decision-label-dont-cast"), 0);
        }
        // Rule 608.2g.
        C::CastAnyOf {
            cards,
            free,
            lands,
            wanted,
            max,
            together,
        } => {
            if let ([], [land]) = (cards.as_slice(), lands.as_slice()) {
                // Rule 712.9: an effect plays a modal double-faced card
                // whose faces are both lands; its player chooses the face.
                let name = out.name(*land, || tr!("decision-fallback-the-card"));
                out.ask(tr!("decision-play-land-face", card = name));
                out.option(tr!("decision-label-dont-play"), 0);
            } else if lands.is_empty() {
                // The spells the cards can be cast as, or any.
                let how_many = max.map_or(HowMany::Several, |n| HowMany::UpTo(n as usize));
                let what = match wanted {
                    Some(_) => out.counted(wanted, &[], how_many),
                    None => {
                        describe_counted(&ObjectFilter::in_zone(FilterZone::Stack), how_many, false)
                    }
                };
                let what = with_together(what, together);
                out.ask(match max {
                    Some(_) => tr!("decision-cast-up-to", what = what),
                    None => tr!("decision-cast-any-of", what = what),
                });
                if *free {
                    out.detail(tr!("decision-without-paying-their-mana-costs"));
                }
                out.option(tr!("decision-label-stop-casting"), 0);
            } else {
                // Rule 305.1: lands among them are played.
                out.ask(tr!("decision-play-and-cast-any-of"));
                out.detail(if *free {
                    tr!("decision-play-and-cast-any-of-free")
                } else {
                    tr!("decision-play-and-cast-any-of-detail")
                });
                out.option(tr!("decision-label-stop"), 0);
            }
        }
        // Rules 608.2g / 118.9 / 712.8a.
        C::CastIfAble {
            card,
            or,
            free,
            optional,
            transformed,
            face_down,
            cost,
            land,
            mana_from,
        } => {
            // Rule 712.8a: cast transformed, it's its back face.
            let name = match out.state.object(*card) {
                Some(o) if *transformed => o.card.turned_over().map_or_else(
                    || out.name(*card, || tr!("decision-fallback-the-card")),
                    |b| i18n::card_name(&b.name),
                ),
                _ => out.name(*card, || tr!("decision-fallback-the-card")),
            };
            let name = if !or.is_empty() {
                // Rule 608.2g: which one, if any, is one choice.
                one_of_the_spells(out.state, *card, or)
            } else if *transformed {
                tr!("decision-card-transformed", card = name)
            } else if *face_down {
                tr!("decision-card-face-down", card = name)
            } else {
                name
            };
            out.ask(match cost {
                // Rules 702.94a / 702.35a / 118.9.
                Some(c) => {
                    let mut parts = vec![];
                    if !c.mana.symbols.is_empty() {
                        parts.push(super::casting::offered_mana(out.state, *card, c));
                    }
                    parts.extend(c.other.iter().map(|x| {
                        super::describe::uncapitalized(&super::describe::describe_cost(x))
                    }));
                    let cost = and_list(&parts);
                    use crate::action::AlternativeCost as A;
                    if parts.is_empty() {
                        tr!("decision-cast-free", card = name)
                    } else {
                        match c.alternative {
                            A::Miracle => {
                                tr!("decision-cast-for-miracle", card = name, cost = cost)
                            }
                            A::Madness => {
                                tr!("decision-cast-for-madness", card = name, cost = cost)
                            }
                            _ => tr!("decision-cast-for", card = name, cost = cost),
                        }
                    }
                }
                // Rule 118.8: "by paying {R}{R} in addition to its other
                // costs", which the permission carries.
                None if let Some(extra) = out
                    .state
                    .play_permissions
                    .iter()
                    .rev()
                    .find(|p| p.card == *card)
                    .and_then(|p| p.extra_mana.as_ref()) =>
                {
                    tr!(
                        "decision-cast-with-additional-cost",
                        card = name,
                        cost = extra.to_string()
                    )
                }
                // Rule 701.18b: played as a land or cast (a land has no mana
                // cost to go unpaid, 305.1).
                None if *land && (!*free || super::only_a_land(out.state, *card)) => {
                    tr!("decision-play", card = name)
                }
                None if *free && *land => tr!("decision-play-free", card = name),
                None if *free => tr!("decision-cast-free", card = name),
                None => tr!("decision-cast", card = name),
            });
            // Discover (rule 701.57a) and the like: a card not cast is put
            // into its owner's hand by the next instruction.
            let to_hand = next_puts_into_hand(out.state, *card);
            let detail = if *optional {
                if *land {
                    tr!("decision-you-may-play-it")
                } else if to_hand {
                    tr!("decision-you-may-cast-it-or-hand")
                } else {
                    tr!("decision-you-may-cast-it")
                }
            } else {
                // Rules 608.2g / 118.8c: declining only once it can't be.
                match mana_from {
                    Some(from) => tr!(
                        "decision-must-play-with-mana-from",
                        what = super::describe::describe_filter_plural(from)
                    ),
                    None if *land => tr!("decision-must-play"),
                    None => tr!("decision-must-cast"),
                }
            };
            if or.is_empty() {
                out.detail(detail);
            }
            out.option(
                if !optional {
                    match cast_if_able(out.state, *card, *land, mana_from.as_ref()) {
                        // Rule 118.3c.
                        IfAble::ByActivatingMana => tr!("decision-label-no-mana-for-it"),
                        _ => tr!("decision-label-cant-be-cast"),
                    }
                } else if !or.is_empty() {
                    tr!("decision-label-dont-cast")
                } else if *land {
                    tr!("decision-label-dont-play")
                } else if to_hand {
                    tr!("decision-label-put-into-hand")
                } else {
                    tr!("decision-label-dont-cast-it")
                },
                0,
            );
        }
        C::Untap {
            max,
            candidates,
            wanted,
        } => {
            let what = out.counted(wanted, candidates, HowMany::UpTo(*max));
            out.ask(tr!("decision-untap-up-to", what = what));
        }
        // Rules 115.7 / 115.7a / 115.7d / 707.10c.
        C::NewTargets {
            entry,
            must_change,
            copy,
            ..
        } => new_targets_words(out, *entry, *must_change, *copy),
        // Rule 700.3.
        C::SeparatePiles {
            chooser,
            face_down_pile,
            piles,
            made,
            at_random,
            choose_later,
            ..
        } => {
            out.ask(if *face_down_pile {
                tr!("decision-separate-face-down-pile")
            } else if *piles == 2 {
                tr!("decision-separate-piles")
            } else {
                tr!(
                    "decision-separate-into-piles",
                    count = *piles,
                    pile = made.len() + 1
                )
            });
            out.detail(if *at_random {
                tr!("decision-separate-piles-at-random-detail", count = *piles)
            } else if *choose_later {
                capitalized(&tr!(
                    "decision-separate-piles-chosen-later-detail",
                    player = out.who(*chooser)
                ))
            } else if *piles == 2 {
                capitalized(&tr!(
                    "decision-separate-piles-detail",
                    player = out.who(*chooser)
                ))
            } else {
                capitalized(&tr!(
                    "decision-separate-many-piles-detail",
                    player = out.who(*chooser),
                    count = *piles
                ))
            });
        }
        // Rule 608.2d.
        C::ChoosePile {
            chosen,
            other,
            piles,
            ..
        } => {
            out.ask(tr!("decision-choose-pile"));
            // What becomes of a pile: it goes somewhere, is turned face up
            // (rule 406.3), or stays.
            let fate = |d: &CardDestination| match d {
                CardDestination::FaceUp => tr!("decision-pile-face-up"),
                CardDestination::Stay => tr!("decision-pile-stays"),
                d => tr!("decision-pile-goes", destination = destination(d)),
            };
            out.detail(if piles.len() > 2 {
                tr!(
                    "decision-choose-pile-of-many-detail",
                    chosen = fate(chosen),
                    other = fate(other)
                )
            } else {
                tr!(
                    "decision-choose-pile-detail",
                    chosen = fate(chosen),
                    other = fate(other)
                )
            });
            for i in 0..piles.len() {
                out.option(
                    match i {
                        0 => tr!("decision-label-first-pile"),
                        1 => tr!("decision-label-second-pile"),
                        _ => tr!("decision-label-nth-pile", pile = i + 1),
                    },
                    i,
                );
            }
        }
        C::GrantPlay {
            max,
            until,
            free,
            cast_only,
            candidates,
            wanted,
        } => {
            let what = out.counted(wanted, candidates, HowMany::UpTo(*max));
            out.ask(if *cast_only {
                tr!(
                    "decision-grant-cast",
                    cards = what,
                    until = play_until(until)
                )
            } else {
                tr!(
                    "decision-grant-play",
                    cards = what,
                    until = play_until(until)
                )
            });
            if *free {
                out.detail(tr!("decision-without-paying-their-mana-costs"));
            }
        }
        // Rule 608.2d.
        C::ChooseObjects {
            candidates,
            count,
            per_type,
            up_to,
            together,
            counter,
            counter_removed,
            chosen_for,
            wanted,
            ..
        } => {
            let any_number = wanted.as_ref().is_some_and(|w| w.any_number);
            // Then the words say the number themselves.
            let up_to = &(*up_to && !any_number);
            let how_many = if any_number {
                HowMany::AnyNumber
            } else if *up_to {
                HowMany::UpTo(*count)
            } else {
                HowMany::Exactly(*count)
            };
            let what = out.counted(wanted, candidates, how_many);
            if let crate::state::ChosenFor::Vote { voter, secretly } = chosen_for {
                // Rule 701.38a.
                vote_words(out, player, *voter, *secretly);
                return;
            }
            out.ask(if *chosen_for == crate::state::ChosenFor::RingBearer {
                // Rule 701.54a.
                tr!("decision-choose-ring-bearer")
            } else if let Some(kind) = counter {
                // Rule 122.6: which one gets a counter of that kind.
                let counter = with_article(&tr!(
                    "decision-counter-noun",
                    counter = super::describe::counter_name(kind)
                ));
                match (up_to, counter_removed) {
                    (false, false) => tr!(
                        "decision-choose-objects-counter",
                        what = what,
                        counter = counter
                    ),
                    (false, true) => tr!(
                        "decision-choose-objects-counter-removed",
                        what = what,
                        counter = counter
                    ),
                    (true, false) => tr!(
                        "decision-choose-objects-up-to-counter",
                        what = what,
                        counter = counter
                    ),
                    (true, true) => tr!(
                        "decision-choose-objects-up-to-counter-removed",
                        what = what,
                        counter = counter
                    ),
                }
            } else if *per_type {
                tr!("decision-choose-objects-per-type", what = what)
            } else if *up_to {
                tr!(
                    "decision-choose-objects-up-to",
                    what = with_together(what, together)
                )
            } else {
                tr!(
                    "decision-choose-objects",
                    what = with_together(what, together)
                )
            });
            if *chosen_for == crate::state::ChosenFor::Secretly {
                out.detail(tr!("decision-choose-secretly"));
            }
        }
        // Rule 701.22a.
        C::Scry { looked } => {
            out.ask(tr!("decision-scry", count = looked.len()));
            out.detail(tr!("decision-scry-detail"));
        }
        // Rule 701.29a: whose library it is.
        C::Fateseal { looked } => {
            let owner = looked
                .first()
                .and_then(|id| out.state.object(*id))
                .map_or(player, |o| o.owner);
            out.ask(tr!("decision-fateseal", count = looked.len()));
            out.detail(tr!("decision-fateseal-detail", whose = out.whose(owner)));
        }
        // Rule 701.25a.
        C::Surveil { looked } => {
            out.ask(tr!("decision-surveil", count = looked.len()));
            out.detail(tr!("decision-surveil-detail"));
        }
        C::ChooseCards {
            min,
            max,
            candidates,
            destination: to,
            rest,
            together,
            wanted,
            ..
        } => {
            // No more than there are.
            let max = &(*max).min(candidates.len());
            let range = if wanted.as_ref().is_some_and(|w| w.any_number) {
                out.counted_cards(wanted, HowMany::AnyNumber)
            } else if min == max {
                out.counted_cards(wanted, HowMany::Exactly(*max))
            } else if *min == 0 {
                tr!(
                    "decision-count-up-to",
                    cards = out.counted_cards(wanted, HowMany::UpTo(*max))
                )
            } else {
                out.counted_cards(wanted, HowMany::Between(*min, *max))
            };
            out.ask(tr!(
                "decision-choose-cards",
                cards = with_together(range, together),
                destination = destination(to)
            ));
            // Rule 401.4: several on top of a library go there in the order
            // they're chosen.
            let ordered = *to == CardDestination::TopOfLibrary && *max > 1;
            match (rest_destination(rest), ordered) {
                (Some(r), true) => out.detail(tr!("decision-choose-cards-ordered", rest = r)),
                (Some(r), false) => out.detail(r),
                (None, true) => out.detail(tr!("decision-order-cards-detail")),
                (None, false) => {}
            }
        }
        // Rule 400.11b.
        C::FromOutsideGame {
            candidates,
            to,
            objects,
            remaining,
            wanted,
            ..
        } => {
            let card = out.counted_cards(wanted, HowMany::Exactly(1));
            let top = *to == crate::effect::CardDestination::TopOfLibrary;
            out.ask(match (top, objects.is_empty()) {
                (true, true) => tr!("decision-from-outside-game-to-top", card = card),
                (false, true) => tr!("decision-from-outside-game", card = card),
                (true, false) => tr!("decision-from-outside-game-or-objects-to-top", card = card),
                (false, false) => tr!("decision-from-outside-game-or-objects", card = card),
            });
            // Rule 400.11b: "up to N cards".
            if *remaining > 1 {
                out.detail(tr!("decision-from-outside-game-up-to", count = *remaining));
            }
            out.option(
                tr!("decision-label-choose-none"),
                candidates.len() + objects.len(),
            );
        }
        // Rule 400.11b.
        C::RevealFromOutsideGame {
            candidates,
            revealed,
            count,
            chooser,
            ..
        } => {
            out.ask(tr!(
                "decision-reveal-from-outside-game",
                cards = cards(*count)
            ));
            out.detail(capitalized(&tr!(
                "decision-reveal-from-outside-game-detail",
                player = out.who(*chooser)
            )));
            if revealed.is_empty() {
                out.option(tr!("decision-label-reveal-none"), candidates.len());
            } else {
                out.option(tr!("decision-label-stop-revealing"), candidates.len());
            }
        }
        // Rule 400.11b.
        C::ChooseRevealedFromOutsideGame { player: p, .. } => {
            out.ask(tr!("decision-choose-revealed", whose = out.whose(*p)));
        }
        // Rules 701.23a / 400.11b.
        C::SearchWithOutsideGame {
            library,
            outside,
            graveyard,
            found,
            count,
            different_names,
            wanted,
            ..
        } => {
            let what = out.counted_cards(wanted, HowMany::Exactly(*count));
            out.ask(tr!("decision-search", cards = what));
            out.detail(if *different_names {
                tr!("decision-search-detail-different-names")
            } else {
                tr!("decision-search-detail")
            });
            if found.is_empty() {
                out.option(
                    tr!("decision-label-find-nothing"),
                    library.len() + outside.len() + graveyard.len(),
                );
            }
        }
        // Rule 608.2d.
        C::ChooseFoundCards {
            player: p, count, ..
        } => {
            out.ask(tr!(
                "decision-choose-found",
                count = *count,
                whose = out.whose(*p)
            ));
            out.detail(tr!("decision-rest-shuffled-into-library"));
        }
        // Rule 122.5.
        C::RemoveCounters {
            from: Target::Object(from),
            options,
            onto: Some(onto),
        } => {
            let name = |id| out.name(id, || tr!("decision-fallback-the-permanent"));
            out.ask(tr!(
                "decision-move-counters",
                from = name(*from),
                to = name(*onto)
            ));
            for (i, o) in options.iter().enumerate() {
                let moved: Vec<String> = o
                    .iter()
                    .filter(|(_, n)| *n > 0)
                    .map(|(k, n)| counters_in_words(*n, k))
                    .collect();
                out.option(
                    if moved.is_empty() {
                        tr!("decision-label-move-none")
                    } else {
                        tr!("decision-label-move", counters = and_list(&moved))
                    },
                    i,
                );
            }
        }
        // Rule 122.1.
        C::RemoveCounters { from, options, .. } => {
            let name = match from {
                Target::Player(p) => out.who(*p),
                Target::Object(id) => out.name(*id, || tr!("decision-fallback-the-permanent")),
                Target::Unchosen => tr!("decision-fallback-the-permanent"),
            };
            out.ask(tr!("decision-remove-counters", permanent = name));
            for (i, o) in options.iter().enumerate() {
                let removed: Vec<String> = o
                    .iter()
                    .filter(|(_, n)| *n > 0)
                    .map(|(k, n)| counters_in_words(*n, k))
                    .collect();
                if removed.is_empty() {
                    out.option(tr!("decision-label-remove-none"), i);
                } else {
                    out.option(
                        tr!("decision-label-remove", counters = and_list(&removed)),
                        i,
                    );
                }
            }
        }
        // Rules 122.6 / 608.2d.
        C::CounterKind {
            object,
            onto: Some(onto),
            ..
        } => {
            let name = out.name(*object, || tr!("decision-fallback-the-permanent"));
            let onto = out.name(*onto, || tr!("decision-fallback-the-permanent"));
            out.ask(tr!(
                "decision-counter-kind-move",
                permanent = name,
                onto = onto
            ));
            out.detail(tr!("decision-counter-kind-move-detail"));
            for (i, label) in super::choice_labels(out.state).into_iter().enumerate() {
                out.option(label, i);
            }
        }
        C::CounterKind {
            object, optional, ..
        } => {
            let name = out.name(*object, || tr!("decision-fallback-the-permanent"));
            out.ask(if *optional {
                tr!("decision-counter-kind-optional", permanent = name)
            } else {
                tr!("decision-counter-kind", permanent = name)
            });
            out.detail(tr!("decision-counter-kind-detail"));
            for (i, label) in super::choice_labels(out.state).into_iter().enumerate() {
                out.option(label, i);
            }
        }
        // Rule 508.4.
        C::AttackTarget {
            creatures, options, ..
        } => {
            let name = creatures.first().map_or_else(
                || tr!("decision-fallback-creature"),
                |c| out.name(*c, || tr!("decision-fallback-creature")),
            );
            out.ask(tr!("decision-attack-target", creature = name));
            for (i, o) in options.iter().enumerate() {
                let label = match o {
                    crate::object::AttackTarget::Player(p) => capitalized(&out.who(*p)),
                    crate::object::AttackTarget::Planeswalker(id)
                    | crate::object::AttackTarget::Battle(id) => {
                        out.name(*id, || tr!("decision-fallback-permanent"))
                    }
                    // Never offered.
                    crate::object::AttackTarget::Nothing { .. } => continue,
                };
                out.option(label, i);
            }
        }
        // Rule 701.14a.
        C::Fight { with, .. } => {
            let name = out.name(*with, || tr!("decision-fallback-creature"));
            out.ask(tr!("decision-fight", creature = name));
        }
        // Rules 608.2d / 120.1.
        C::DamageRecipient {
            player,
            planeswalkers,
            ..
        } => {
            out.ask(tr!("decision-damage-recipient"));
            out.option(capitalized(&out.who(*player)), 0);
            for (i, pw) in planeswalkers.iter().enumerate() {
                let label = out.name(*pw, || tr!("decision-fallback-permanent"));
                out.option(label, i + 1);
            }
        }
        // Rule 612.1.
        C::ChangeText { .. } => {
            out.ask(tr!("decision-change-text"));
            for (i, label) in super::choice_labels(out.state).into_iter().enumerate() {
                out.option(capitalized(&label), i);
            }
        }
        // Rules 612.1 / 612.2a.
        C::ChangeCreatureType {
            from, not_to, to, ..
        } => {
            out.ask(match (from, to) {
                (None, None) => tr!("decision-change-creature-type"),
                (None, Some(to)) => {
                    tr!("decision-change-creature-type-to", kind = i18n::subtype(to))
                }
                (Some(f), _) => tr!(
                    "decision-change-creature-type-from",
                    kind = i18n::subtype(f)
                ),
            });
            if from.is_some() && !not_to.is_empty() {
                let kinds: Vec<String> = not_to.iter().map(|t| i18n::subtype(t)).collect();
                out.detail(tr!(
                    "decision-change-creature-type-not",
                    kinds = or_list(&kinds)
                ));
            }
        }
        // Rules 608.2d / 205.3m.
        C::CreatureType => out.ask(tr!("decision-creature-type")),
        C::CreatureTypeOtherThan { other_than } => {
            out.ask(tr!("decision-creature-type"));
            let kinds: Vec<String> = other_than.iter().map(|t| i18n::subtype(t)).collect();
            out.detail(tr!(
                "decision-change-creature-type-not",
                kinds = or_list(&kinds)
            ));
        }
        C::CreatureTypeAmong { among, secretly } => {
            let kinds: Vec<String> = among.iter().map(|t| i18n::subtype(t)).collect();
            out.ask(tr!("decision-choose-among", options = or_list(&kinds)));
            if *secretly {
                out.detail(tr!("decision-choose-secretly"));
            }
            for k in kinds {
                out.name_answer(k);
            }
        }
        // Rules 608.2d / 201.4.
        C::CardName { kind } => {
            use crate::ability::EnterChoiceKind as K;
            out.ask(match kind {
                K::NonlandCardName => tr!("decision-nonland-card-name"),
                K::LandCardName => tr!("decision-land-card-name"),
                K::CreatureCardName => tr!("decision-creature-card-name"),
                K::ArtifactCardName => tr!("decision-artifact-card-name"),
                K::NonbasicLandCardName => tr!("decision-nonbasic-land-card-name"),
                K::NotBasicLandCardName | K::SecondCardName => {
                    tr!("decision-not-basic-land-card-name")
                }
                K::NonartifactNonlandCardName => tr!("decision-nonartifact-nonland-card-name"),
                K::NoncreatureNonlandCardName => tr!("decision-noncreature-nonland-card-name"),
                // Any card name.
                K::CardName
                | K::CreatureType
                | K::Color
                | K::SecondColor
                | K::OddOrEven
                | K::Direction
                | K::PayAnyLife
                | K::PayLifeUpTo { .. }
                | K::Becomes { .. }
                | K::PayLifeOrEnterTapped(_)
                | K::CardType
                | K::BasicLandType
                | K::LandType
                | K::SecondBasicLandType
                | K::PlaneswalkerType
                | K::AnchorWord
                | K::WordOfEachPlayer
                | K::BeholdOrEnterTapped
                | K::MayEnterTapped
                | K::Riot
                | K::Tribute(_)
                | K::Unleash
                | K::AttackTarget
                | K::Counter
                | K::Player
                | K::Opponent
                | K::SecretOpponent
                | K::Number { .. } => tr!("decision-card-name"),
            });
        }
        // Rules 608.2d / 105.1.
        C::Color => {
            out.ask(tr!("decision-color"));
            color_options(out);
        }
        // Rules 608.2d / 205.2a: an option per card type.
        C::CardType => {
            out.ask(tr!("decision-card-type"));
            for (i, t) in crate::card::CardType::ALL.iter().enumerate() {
                out.option(capitalized(&super::describe::card_type_name(*t, 1)), i);
            }
        }
        // Rules 608.2d / 110.4: an option per permanent type.
        C::PermanentType => {
            out.ask(tr!("decision-permanent-type"));
            for (i, t) in crate::card::CardType::PERMANENT_TYPES.iter().enumerate() {
                out.option(capitalized(&super::describe::card_type_name(*t, 1)), i);
            }
        }
        // Rules 608.2d / 205.2a: an option per type the text names.
        C::CardTypeAmong { among } => {
            out.ask(tr!("decision-card-type"));
            for (i, t) in among.iter().enumerate() {
                out.option(capitalized(&super::describe::card_type_name(*t, 1)), i);
            }
        }
        C::FriendOrFoe { of } => {
            out.ask(tr!("decision-friend-or-foe", player = out.who(*of)));
            out.option(tr!("decision-friend"), 0);
            out.option(tr!("decision-foe"), 1);
        }
        // Rules 608.2d / 105.3.
        // The answer is a bitmask over `Color::ALL`: label `i` is bit `i`.
        C::Colors => {
            out.ask(tr!("decision-colors"));
            out.detail(tr!("decision-colors-detail"));
            color_options(out);
        }
        C::Number { min, max, secretly } => {
            out.ask(match max {
                Some(max) => tr!("decision-number", min = *min, max = *max),
                None => tr!("decision-number-at-least", min = *min),
            });
            if *secretly {
                out.detail(tr!("decision-choose-secretly"));
            }
        }
        C::NumberAmong { guess: true, .. } => {
            let chooser = out
                .state
                .paused_resolution
                .as_ref()
                .map_or(player, |p| p.ctx.controller);
            out.ask(tr!("decision-number-guess", player = out.who(chooser)));
        }
        C::NumberAmong { .. } => {
            out.ask(tr!("decision-number-among"));
            out.detail(tr!("decision-choose-secretly"));
        }
        // Rule 701.38a.
        C::Vote {
            voter, secretly, ..
        } => vote_words(out, player, *voter, *secretly),
        // Rule 608.2d: 0 lets the high bid stand.
        C::BidLife {
            high, high_bidder, ..
        } => {
            out.ask(tr!("decision-bid-life", least = *high + 1));
            out.detail(capitalized(&tr!(
                "decision-bid-life-detail",
                whose = out.whose(*high_bidder),
                high = *high
            )));
        }
        // Rules 605.3 / 608.2d.
        C::ActivateManaAbilities {
            permanents,
            may_stop,
        } => {
            out.ask(tr!("decision-activate-mana-abilities"));
            out.detail(tr!(
                "decision-activate-mana-abilities-detail",
                count = permanents.len()
            ));
            if *may_stop {
                out.option(tr!("decision-label-stop"), 0);
            }
        }
        // Rules 309.2a / 701.49a.
        C::ChooseDungeon { .. } => out.ask(tr!("decision-choose-dungeon")),
        // Rules 309.5a / 701.49b.
        C::ChooseRoom { dungeon, .. } => {
            let name = out.name(*dungeon, || tr!("decision-fallback-the-dungeon"));
            out.ask(tr!("decision-choose-room", dungeon = name));
        }
        // Rules 608.2d / 205.3i.
        C::LandType => {
            out.ask(tr!("decision-land-type"));
            for t in crate::subtypes::LAND_TYPES {
                out.name_answer(i18n::subtype(t));
            }
        }
        // Rules 608.2d / 205.3j.
        C::PlaneswalkerType => {
            out.ask(tr!("decision-planeswalker-type"));
            for t in crate::subtypes::PLANESWALKER_TYPES {
                out.name_answer(i18n::subtype(t));
            }
        }
        C::NonbasicLandType => {
            out.ask(tr!("decision-nonbasic-land-type"));
            for t in crate::subtypes::nonbasic_land_types() {
                out.name_answer(i18n::subtype(t));
            }
        }
        // Rules 608.2d / 305.6.
        C::BasicLandType | C::SecondBasicLandType => {
            out.ask(tr!("decision-basic-land-type"));
            for t in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
                out.name_answer(i18n::subtype(t));
            }
        }
        // Rules 608.2d / 120.3.
        C::DivideDamage {
            source,
            amount,
            candidates,
            wanted,
        } => {
            let name = out.name(*source, || tr!("decision-fallback-source"));
            out.ask(tr!(
                "decision-divide-damage",
                source = name,
                amount = *amount
            ));
            let what = out.counted(wanted, candidates, HowMany::Several);
            out.detail(tr!("decision-divide-damage-detail", what = what));
        }
        C::DistributeCounters {
            counter,
            count,
            candidates,
            wanted,
        } => {
            let what = out.counted(wanted, candidates, HowMany::Several);
            out.ask(tr!(
                "decision-distribute-counters",
                counters = counters_in_words(*count, counter),
                what = what
            ));
        }
        // Rules 106.8 / 106.1a.
        C::HybridMana { options, .. } => {
            out.ask(tr!("decision-hybrid-mana"));
            for (i, m) in options.iter().enumerate() {
                out.option(
                    capitalized(&tr!("decision-label-mana", mana = m.to_string())),
                    i,
                );
            }
        }
        // Rule 613.7m.
        C::OrderTimestamps { .. } => {
            out.ask(tr!("decision-order-timestamps"));
            out.detail(tr!("decision-order-timestamps-detail"));
        }
        // Rule 404.2.
        C::ArrangeGraveyard { .. } => {
            out.ask(tr!("decision-arrange-graveyard"));
            out.detail(tr!("decision-order-cards-detail"));
        }
        // Rule 401.4.
        C::OrderCards { bottom, .. } => {
            out.ask(if *bottom {
                tr!("decision-order-cards-bottom")
            } else {
                tr!("decision-order-cards-top")
            });
            out.detail(tr!("decision-order-cards-detail"));
        }
        // Rule 401.4.
        C::LibraryPositions { top, .. } => match top {
            None => {
                out.ask(tr!("decision-library-positions"));
                out.detail(tr!("decision-library-positions-detail"));
            }
            Some(_) => {
                out.ask(tr!("decision-library-positions-bottom"));
                out.detail(tr!("decision-library-positions-bottom-detail"));
            }
        },
        // Rule 608.2d.
        C::ChoiceOf { .. } => {
            out.ask(tr!("decision-choose-one"));
            for (i, label) in super::choice_labels(out.state).into_iter().enumerate() {
                out.option(label, i);
            }
        }
        // Rule 614.1a.
        C::ApplyReplacement {
            source, ability, ..
        } => {
            let name = out.name(*source, || tr!("decision-fallback-permanent"));
            out.source = Some(name.clone());
            let instead =
                crate::engine::resolve::optional_replacement(out.state, *source, *ability);
            let what = instead
                .as_ref()
                .map_or_else(|| tr!("decision-instead-apply"), describe_instead);
            out.ask(tr!(
                "decision-apply-replacement",
                source = name,
                instead = what
            ));
            let ways = match &instead {
                Some(crate::ability::Instead::OneOf(ways)) => ways.clone(),
                _ => vec![],
            };
            if ways.is_empty() {
                out.detail(tr!("decision-apply-replacement-detail"));
                out.yes_no(tr!("decision-label-yes"), tr!("decision-label-no"));
            } else {
                // Rule 614.1a: one of its ways to replace the event, or
                // none; the ways first.
                out.detail(tr!("decision-apply-replacement-ways-detail"));
                for (i, way) in ways.iter().enumerate() {
                    out.option(describe_instead(way), i + 1);
                }
                out.option(tr!("decision-label-dont-apply-it"), 0);
            }
        }
        // Rules 603.5 / 608.2d.
        // Rules 510.1 / 109.5.
        C::AssignItsDamageYourself { attacker, assigner } => {
            let name = out.name(*attacker, || tr!("decision-fallback-creature"));
            out.source = Some(name.clone());
            out.ask(tr!("decision-assign-damage-yourself", creature = name));
            out.detail(capitalized(&tr!(
                "decision-assign-damage-yourself-detail",
                player = out.who(*assigner)
            )));
            out.yes_no(tr!("decision-label-yes"), tr!("decision-label-no"));
        }
        C::Optional { text, effect } => {
            out.ask(super::describe::optional_description(
                text.as_deref(),
                effect,
            ));
            out.yes_no(tr!("decision-label-yes"), tr!("decision-label-no"));
        }
        // Rule 701.34a. Answered with `ChooseTargets`; none is an answer.
        C::Proliferate { .. } => {
            out.ask(tr!("decision-proliferate"));
            out.detail(tr!("decision-proliferate-detail"));
        }
        // Rules 118.12 / 118.12a.
        C::ChooseCost { options, .. } => {
            let costs: Vec<String> = options.iter().map(describe_resolution_cost).collect();
            out.ask(match costs.as_slice() {
                [one] => one.clone(),
                _ => tr!("decision-choose-cost"),
            });
            if costs.len() > 1 {
                for (i, c) in costs.into_iter().enumerate() {
                    out.option(c, i);
                }
            } else {
                out.option(tr!("decision-label-pay"), 0);
            }
            out.option(tr!("decision-label-dont-pay"), options.len());
        }
        // Rule 118.12. Declined with `PayCost` and no payment.
        C::PayCost {
            mana,
            life,
            exile_from_graveyard,
            exile,
            collect_evidence,
            waterbend,
            sacrifice,
            sacrifice_count,
            perform,
            discard,
            x_color,
            otherwise,
            any_number_of_times,
            wanted,
            ..
        } => {
            let mut parts = vec![];
            // Rules 107.1c / 107.3: "any amount of {R}", red mana only.
            if *any_number_of_times {
                // Rule 118.12.
                parts.push(tr!(
                    "decision-pay-part-any-number-of-times",
                    mana = mana.to_string()
                ));
            } else if let Some(c) = x_color {
                parts.push(tr!(
                    "decision-pay-part-any-amount-of",
                    mana = format!("{{{}}}", c.symbol())
                ));
            } else if !mana.symbols.is_empty() {
                parts.push(if *waterbend {
                    tr!("decision-pay-part-waterbend", mana = mana.to_string())
                } else {
                    tr!("decision-pay-part-mana", mana = mana.to_string())
                });
            }
            if *life > 0 {
                // "Pay {2} and 3 life".
                parts.push(if !mana.symbols.is_empty() && !waterbend {
                    tr!("decision-pay-part-and-life", life = *life)
                } else {
                    tr!("decision-pay-part-life", life = *life)
                });
            }
            if *exile_from_graveyard > 0 {
                parts.push(tr!(
                    "decision-pay-part-exile-from-graveyard",
                    cards = cards(*exile_from_graveyard as usize)
                ));
            }
            if let Some(n) = collect_evidence {
                parts.push(tr!("decision-pay-part-collect-evidence", amount = *n));
            }
            // Rule 118.12: "and sacrifice a [permanent]".
            if !sacrifice.is_empty() {
                parts.push(tr!(
                    "decision-pay-part-sacrifice",
                    permanent = out
                        .counted_to_sacrifice(wanted, HowMany::Exactly(*sacrifice_count as usize))
                ));
            }
            // Rule 118.12: "and discard a card".
            if *discard > 0 {
                parts.push(tr!(
                    "decision-pay-part-discard",
                    cards = cards(*discard as usize)
                ));
            }
            // Rule 118.1: what the payer does as part of the cost.
            for effect in perform {
                parts.push(super::describe::uncapitalized(
                    &super::describe::describe_effect(effect),
                ));
            }
            // Objects the cost exiles with nothing to choose.
            if !exile.is_empty() {
                let names: Vec<String> = exile
                    .iter()
                    .map(|id| out.name(*id, || tr!("decision-fallback-card")))
                    .collect();
                parts.insert(0, tr!("decision-pay-part-exile", cards = and_list(&names)));
            }
            out.ask(if parts.is_empty() {
                tr!("decision-pay-cost")
            } else {
                capitalized(&and_list(&parts))
            });
            // Rule 118.12: "counter it unless its controller pays" for one
            // of several spells and abilities: which one this is for.
            if let Some(crate::effect::Effect::MarkUnpaid(id)) = otherwise.as_deref() {
                let item = stack_item_name(out, *id);
                out.detail(tr!("decision-pay-or-countered", item = item));
            }
        }
    }
}

/// A spell or ability on the stack, by its id (a spell's object id or an
/// ability's `StackEntry::ability_id`), in words.
fn stack_item_name(out: &Prompt, id: ObjectId) -> String {
    let entry =
        out.state.stack.iter().find(|e| {
            e.ability_id == Some(id) || matches!(e.source, StackSource::Spell(s) if s == id)
        });
    match entry.map(|e| &e.source) {
        Some(StackSource::Ability { source_name, .. }) => {
            tr!("decision-ability-of", source = Arg::name(source_name))
        }
        _ => out.name(id, || tr!("decision-fallback-spell")),
    }
}

/// Rule 614.1a: what an optional replacement would do, for the question
/// asked ("twice that many instead").
fn describe_instead(instead: &crate::ability::Instead) -> String {
    use crate::ability::Instead as I;
    match instead {
        I::CreateTokenCopies(_) => tr!("decision-instead-token-copies"),
        I::CreateCopiesOfChosen(among) => tr!(
            "decision-instead-copies-of-chosen",
            what = super::describe::describe_filter_a(among)
        ),
        I::Double => tr!("decision-instead-double"),
        // Rule 614.1a: "that many [token] instead".
        I::CreateTokens(def) => tr!("decision-instead-tokens", token = Arg::name(&def.name)),
        I::OneOf(_) => tr!("decision-instead-other-tokens"),
        // Rule 614.1a: where a card that would be put into a graveyard
        // goes instead.
        I::Exile | I::ExileWithSource(_) | I::ExileWithCounters(_) => {
            tr!("decision-instead-exile")
        }
        I::ShuffleIntoLibrary => tr!("decision-instead-shuffle-into-library"),
        I::PutOnTopOfLibrary => tr!("decision-instead-top-of-library"),
        I::PutOnBottomOfLibrary => tr!("decision-instead-bottom-of-library"),
        I::ReturnToHand => tr!("decision-instead-to-hand"),
        I::EntersUnderYourControl => tr!("decision-instead-your-control"),
        I::Effect(effect) => {
            let words = super::describe::uncapitalized(&super::describe::describe_effect(effect));
            // One without words of its own.
            match words.contains(&tr!("effect-other")) {
                true => tr!("decision-instead-apply"),
                false => words,
            }
        }
        // Rule 701.20a: revealed, then as the inner replacement says.
        I::Reveal(inner) => describe_instead(inner),
        // Replacements of other events: worded generally.
        I::PutOntoBattlefield
        | I::Triple
        | I::Produces(_)
        | I::ProducesInsteadOf { .. }
        | I::Then(..)
        | I::ProducesType { .. }
        | I::Half { .. }
        | I::AlsoCreateToken(_)
        | I::AlsoCreateThatMany(_)
        | I::CreateOneOfEach(_)
        | I::Optional(_)
        | I::NextTimeOnly(_)
        | I::Plus(_)
        | I::RaiseTo(_)
        | I::LowerTo(_)
        | I::SetTo(_)
        | I::RedirectTo(_)
        | I::RedirectToSourcesController
        | I::RedirectToYou
        | I::RedirectToItsController
        | I::ReducesLifeTotalTo(_)
        | I::RemovesAllButCounters(_)
        | I::Regenerate
        | I::WinTheGame
        | I::EffectThenEvent(_)
        | I::EventThenEffect(_)
        | I::BecomeMana(_)
        | I::MayPutOnTopOfLibrary { .. }
        | I::SearchTopCards(_)
        | I::EnterAsCopyOf(_)
        | I::Exactly { .. }
        | I::EntersWithCounters { .. } => tr!("decision-instead-apply"),
    }
}

/// Rule 208.2b: one option of "it becomes your choice of ..." in words ("1/6
/// Wall with defender").
fn becomes_words(c: &crate::effect::CharacteristicChanges) -> String {
    let mut words = vec![];
    if let Some((p, t)) = c.set_base_pt {
        words.push(tr!("decision-pt", power = p, toughness = t));
    }
    words.extend(c.add_subtypes.iter().map(|s| i18n::subtype(s)));
    words.extend(
        c.add_types
            .iter()
            .map(|t| super::describe::card_type_name(*t, 1)),
    );
    let characteristics = words
        .into_iter()
        .rev()
        .reduce(|rest, first| tr!("decision-words-joined", first = first, rest = rest));
    let abilities: Vec<String> = c
        .add_abilities
        .iter()
        .map(|a| super::describe::uncapitalized(&super::describe::describe_ability(a)))
        .collect();
    let text = match (characteristics, abilities.is_empty()) {
        (None, true) => return tr!("decision-becomes-unchanged"),
        (Some(c), true) => c,
        (None, false) => and_list(&abilities),
        (Some(c), false) => tr!(
            "decision-becomes-with",
            characteristics = c,
            abilities = and_list(&abilities)
        ),
    };
    capitalized(&text)
}

/// A combination of abilities to choose, in words ("first strike and
/// lifelink").
pub(super) fn chosen_abilities(abilities: &[Keyword]) -> String {
    let names: Vec<String> = abilities
        .iter()
        .map(super::describe::keyword_name)
        .collect();
    and_list(&names)
}

/// Rule 701.38a: a vote, the player's own or another player's they choose.
fn vote_words(out: &mut Prompt, player: PlayerId, voter: PlayerId, secretly: bool) {
    out.ask(if voter == player {
        tr!("decision-vote")
    } else {
        tr!("decision-vote-for-another", whose = out.whose(voter))
    });
    if secretly {
        out.detail(tr!("decision-vote-secretly"));
    }
}

/// Rules 614.12a / 614.12c: the two words of "choose [A] or [B]." or "each
/// player chooses [A] or [B]." in the card's oracle text.
pub(crate) fn anchor_words(card: &crate::card::CardDefinition) -> Option<(String, String)> {
    let oracle = crate::registry::oracle_text(card.oracle_id.as_ref()?)?;
    let at = [", choose ", "each player chooses "]
        .iter()
        .find_map(|before| Some(oracle.find(before)? + before.len()))?;
    let rest = &oracle[at..];
    let end = rest.find('.')?;
    let (a, b) = rest[..end].split_once(" or ")?;
    (!a.contains(' ') && !b.contains(' ')).then(|| (a.to_string(), b.to_string()))
}

/// Rules 115.7 / 707.10c: "you may choose new targets" for the spell or
/// ability at stack index `entry`: what it targets now, and (115.7d) the
/// answer that keeps those targets, unless they must change (115.7a). The
/// same targets given again keep them (`EffectChoice::NewTargets::current`);
/// no label is served for it.
fn new_targets_words(out: &mut Prompt, entry: usize, must_change: bool, copy: bool) {
    let Some(e) = out.state.stack.get(entry) else {
        out.ask(tr!("decision-new-targets"));
        return;
    };
    let name = match &e.source {
        StackSource::Spell(id) => out.name(*id, || tr!("decision-fallback-spell")),
        StackSource::Ability { source_name, .. } => {
            tr!("decision-ability-of", source = Arg::name(source_name))
        }
    };
    let what = if copy {
        tr!("decision-copy-of", spell = name)
    } else {
        name
    };
    let now: Vec<String> = e.targets.iter().filter_map(|t| out.target(t)).collect();
    // The plural form: several targets, or one (none reads as one).
    let count = now.len().max(1);
    out.ask(if must_change {
        tr!("decision-new-target-must", count = count, what = what)
    } else {
        tr!("decision-new-targets-for", what = what)
    });
    out.detail(match (now.is_empty(), must_change) {
        (true, true) => tr!("decision-new-targets-none-must"),
        (true, false) => tr!("decision-new-targets-none"),
        (false, true) => tr!(
            "decision-new-targets-must",
            targets = and_list(&now),
            count = count
        ),
        (false, false) => tr!(
            "decision-new-targets-keep",
            targets = and_list(&now),
            count = count
        ),
    });
}
