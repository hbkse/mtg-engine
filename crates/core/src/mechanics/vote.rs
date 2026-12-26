//! Voting (keyword action 701.38).
//!
//! 701.38a-b: each player votes for one of the choices an instruction
//! offers: words, colors, players, or objects (`Ballot`). In turn order
//! from the player it names ("starting with you, each player votes"), or
//! secretly, the votes then being revealed. 701.38d: a player with
//! additional votes casts them as they'd otherwise vote.
//!
//! How it's built: `Effect::Vote` asks each voter in turn
//! (`EffectChoice::Vote`, or `EffectChoice::ChooseObjects` for an object)
//! and keeps the votes in `ResolutionContext::votes`. A secret vote is seen
//! by whoever chose it until the last is cast. The rest of the text reads
//! those votes:
//! - how many something got: [`Amount::votes`], [`Amount::votes_for_player`],
//!   [`Amount::votes_for_objects`];
//! - "if [A] gets more votes": [`Condition::more_votes`]; "with the most
//!   votes or tied for most votes": [`Condition::most_votes`] for a word or
//!   color, [`Objects::MostVoted`] for objects ([`Objects::VotedFor`]: those
//!   with one or more votes);
//! - "for each [A] vote, [the voter ...]": [`Effect::for_each_vote`], "that
//!   player" being the voter.
//!
//! Additional votes are static abilities of a player
//! (`StaticAbility::AdditionalVote`), as is another player's choosing how
//! they vote ([`StaticAbility::chooses_votes_of`]). "Whenever players finish
//! voting" is `GameEvent::PlayersFinishedVoting`, whose votes the ability
//! reads the same way, with `PlayerRef::OpponentsVoting` for "each opponent
//! who voted for a choice you [voted / didn't vote] for". 701.38c: all of
//! them are about an actual vote, so nothing but `Effect::Vote` fires them.

use crate::ability::{StaticAbility, Trigger};
use crate::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use crate::engine::triggers;
use crate::event::{EventFilter, EventKind, GameEvent};
use crate::i18n::{Arg, msg};
use crate::ids::{ObjectId, PlayerId};
use crate::mana::Color;
use crate::state::{ChosenFor, EffectChoice, GameState, ResolutionContext};
use crate::target::{ControllerFilter, ObjectFilter};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// What the players vote for (rule 701.38a).
#[derive(
    Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, mtg_engine_derive::Walk,
)]
pub enum Ballot {
    /// "[A] or [B]": these words or colors.
    Choices(Vec<VoteChoice>),
    /// "A player", "another player": those `PlayerRef` denotes, "that
    /// player" being the voter.
    Players(PlayerRef),
    /// "A nonland permanent you don't control": an object matching the
    /// filter ("you" is the spell or ability's controller); `up_to_one`: or
    /// none ("up to one creature").
    Objects {
        filter: ObjectFilter,
        up_to_one: bool,
    },
}

/// A word or a color to vote for.
#[derive(
    Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, mtg_engine_derive::Walk,
)]
pub enum VoteChoice {
    /// A word, in English as printed ("time").
    Word(String),
    Color(Color),
}

impl VoteChoice {
    pub(crate) fn arg(&self) -> Arg {
        match self {
            VoteChoice::Word(w) => Arg::card_text(w.clone()),
            VoteChoice::Color(c) => crate::engine::log::color(*c).into(),
        }
    }

    /// The choice in words.
    pub(crate) fn label(&self) -> String {
        match self {
            VoteChoice::Word(w) => crate::i18n::card_text(w),
            VoteChoice::Color(c) => crate::engine::log::color(*c).render(),
        }
    }
}

/// What a vote is for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum VoteFor {
    /// The word or color at this index of the ballot.
    Choice(usize),
    Player(PlayerId),
    Object(ObjectId),
}

/// A vote cast (rule 701.38a).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Vote {
    /// Whose vote it is.
    pub voter: PlayerId,
    /// Who chose what it's for: the voter, unless an effect has another
    /// player choose how they vote.
    pub chosen_by: PlayerId,
    pub vote: VoteFor,
    /// A secret vote not yet revealed: only `chosen_by` sees it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub secret: bool,
}

/// How far an `Effect::Vote` has come (engine-internal but `Begin`).
#[derive(
    Clone,
    Debug,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum VoteStep {
    #[default]
    Begin,
    /// This player votes, as many times as they must and may.
    Turn(PlayerId),
    /// This player may vote an additional time.
    May(PlayerId),
    /// This player casts one vote.
    Cast(PlayerId),
    /// The object chosen gets this player's vote.
    Record(PlayerId),
    /// Every player has voted.
    End,
}

/// What an amount counts the votes for.
#[derive(
    Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, mtg_engine_derive::Walk,
)]
pub enum VotesFor {
    /// The word or color at this index of the ballot.
    Choice(usize),
    /// These players (in all).
    Player(PlayerRef),
    /// These objects (in all).
    Objects(Box<Objects>),
    /// Whatever got the most (0 without votes).
    Most,
}

impl Effect {
    /// "Starting with you, each player votes for [A] or [B]" (rule 701.38a),
    /// the words as printed; `Amount::votes(0)` is the number for the first.
    pub fn vote(words: &[&str]) -> Effect {
        Effect::Vote {
            on: Ballot::Choices(
                words
                    .iter()
                    .map(|w| VoteChoice::Word(w.to_string()))
                    .collect(),
            ),
            secretly: false,
            step: VoteStep::Begin,
        }
    }

    /// "... votes for blue, black, red, or green".
    pub fn vote_for_color(colors: &[Color]) -> Effect {
        Effect::Vote {
            on: Ballot::Choices(colors.iter().map(|c| VoteChoice::Color(*c)).collect()),
            secretly: false,
            step: VoteStep::Begin,
        }
    }

    /// "... votes for a player" (`PlayerRef::EachPlayer`), "for another
    /// player" (`PlayerRef::EachOtherThanThatPlayer`).
    pub fn vote_for_player(players: PlayerRef) -> Effect {
        Effect::Vote {
            on: Ballot::Players(players),
            secretly: false,
            step: VoteStep::Begin,
        }
    }

    /// "... votes for [an object]", in any zone the filter names.
    pub fn vote_for_object(filter: ObjectFilter) -> Effect {
        Effect::Vote {
            on: Ballot::Objects {
                filter,
                up_to_one: false,
            },
            secretly: false,
            step: VoteStep::Begin,
        }
    }

    /// "... votes for up to one [object]".
    pub fn vote_for_up_to_one(filter: ObjectFilter) -> Effect {
        Effect::Vote {
            on: Ballot::Objects {
                filter,
                up_to_one: true,
            },
            secretly: false,
            step: VoteStep::Begin,
        }
    }

    /// "Each player secretly votes for ..., then those votes are revealed",
    /// of a vote.
    pub fn secretly(mut self) -> Effect {
        match &mut self {
            Effect::Vote { secretly, .. } => *secretly = true,
            other => panic!("only a vote is secret: {other:?}"),
        }
        self
    }

    /// "For each [choice] vote, ...": once for each vote for the word or
    /// color at `choice`, "that player" (`PlayerRef::ThatPlayer`) being the
    /// voter.
    pub fn for_each_vote(choice: usize, effect: Effect) -> Effect {
        Effect::ForEachVote {
            choice,
            effect: Box::new(effect),
        }
    }
}

impl Amount {
    /// The votes the word or color at `choice` got.
    pub fn votes(choice: usize) -> Amount {
        Amount::Votes(VotesFor::Choice(choice))
    }

    /// "Each vote [player] received".
    pub fn votes_for_player(player: PlayerRef) -> Amount {
        Amount::Votes(VotesFor::Player(player))
    }

    /// The votes `what` got ("that many", for each creature with votes).
    pub fn votes_for_objects(what: Objects) -> Amount {
        Amount::Votes(VotesFor::Objects(Box::new(what)))
    }
}

impl Condition {
    /// "If [a] gets more votes" than [b].
    pub fn more_votes(a: usize, b: usize) -> Condition {
        Condition::AmountAtLeast {
            amount: Amount::Minus(Box::new(Amount::votes(a)), Box::new(Amount::votes(b))),
            n: 1,
        }
    }

    /// The word or color at `choice` got the most votes, or is tied for the
    /// most.
    pub fn most_votes(choice: usize) -> Condition {
        Condition::All(vec![
            Condition::AmountAtLeast {
                amount: Amount::votes(choice),
                n: 1,
            },
            Condition::AmountAtLeast {
                amount: Amount::Minus(
                    Box::new(Amount::votes(choice)),
                    Box::new(Amount::Votes(VotesFor::Most)),
                ),
                n: 0,
            },
        ])
    }
}

impl StaticAbility {
    /// "While voting, you get an additional vote" (rule 701.38d).
    pub fn additional_vote() -> StaticAbility {
        StaticAbility::AdditionalVote { optional: false }
    }

    /// "While voting, you may vote an additional time" (rule 701.38d).
    pub fn may_vote_additional_time() -> StaticAbility {
        StaticAbility::AdditionalVote { optional: true }
    }

    /// "You choose how [players] vote": with several such effects on a
    /// player, the latest wins (613.7).
    pub fn chooses_votes_of(players: ControllerFilter) -> StaticAbility {
        StaticAbility::ForPlayers {
            players,
            ability: Box::new(StaticAbility::VotesChosen),
        }
    }
}

impl Trigger {
    /// "Whenever players finish voting" (rule 701.38).
    pub fn players_finish_voting() -> Trigger {
        Trigger::On(EventFilter::new(EventKind::PlayersFinishedVoting))
    }
}

/// The choices of the ballot for `voter`.
fn choices(s: &GameState, ctx: &ResolutionContext, on: &Ballot, voter: PlayerId) -> Vec<VoteFor> {
    match on {
        Ballot::Choices(all) => (0..all.len()).map(VoteFor::Choice).collect(),
        Ballot::Players(who) => {
            let mut ctx = ctx.clone();
            ctx.that_player = Some(voter);
            crate::engine::resolve::players(s, &ctx, *who)
                .into_iter()
                .map(VoteFor::Player)
                .collect()
        }
        Ballot::Objects { filter, .. } => {
            crate::engine::resolve::object_ids(s, ctx, &Objects::Matching(filter.clone()))
                .into_iter()
                .map(VoteFor::Object)
                .collect()
        }
    }
}

/// Who chooses how `voter` votes: the player the latest such effect names,
/// or the voter.
fn chooser(s: &GameState, voter: PlayerId) -> PlayerId {
    s.player_statics_with_sources(voter)
        .into_iter()
        .rev()
        .find(|(st, ..)| *st == StaticAbility::VotesChosen)
        .map_or(voter, |(_, by, _)| by)
}

/// One step of an `Effect::Vote` (rule 701.38): what follows goes on
/// `queue`; a question to ask is returned.
pub(crate) fn step(
    s: &mut GameState,
    ctx: &mut ResolutionContext,
    queue: &mut VecDeque<Effect>,
    on: &Ballot,
    secretly: bool,
    step: &VoteStep,
) -> Option<(PlayerId, EffectChoice)> {
    let then = |step| Effect::Vote {
        on: on.clone(),
        secretly,
        step,
    };
    match *step {
        VoteStep::Begin => {
            ctx.votes.clear();
            queue.push_front(then(VoteStep::End));
            // Rules 701.38a / 101.4: in turn order from the player named, or
            // from the active player when they vote at once.
            let voters = if secretly {
                PlayerRef::EachPlayer
            } else {
                PlayerRef::EachPlayerStartingWithYou
            };
            let voters = crate::engine::resolve::players(s, ctx, voters);
            for p in voters.into_iter().rev() {
                queue.push_front(then(VoteStep::Turn(p)));
            }
        }
        // Rule 701.38d: additional votes are cast at the same time as the
        // player would otherwise vote.
        VoteStep::Turn(p) => {
            if choices(s, ctx, on, p).is_empty() {
                return None;
            }
            let additional = |s: &GameState, may: bool| {
                s.player_statics_with_sources(p)
                    .iter()
                    .filter(|(st, ..)| *st == StaticAbility::AdditionalVote { optional: may })
                    .count()
            };
            for _ in 0..additional(s, true) {
                queue.push_front(then(VoteStep::May(p)));
            }
            for _ in 0..1 + additional(s, false) {
                queue.push_front(then(VoteStep::Cast(p)));
            }
        }
        VoteStep::May(p) => {
            return Some((
                p,
                EffectChoice::Optional {
                    text: None,
                    effect: Box::new(then(VoteStep::Cast(p))),
                },
            ));
        }
        VoteStep::Cast(p) => {
            let options = choices(s, ctx, on, p);
            let by = chooser(s, p);
            let may_abstain = matches!(
                on,
                Ballot::Objects {
                    up_to_one: true,
                    ..
                }
            );
            match (&options[..], on) {
                ([], _) => {}
                // One choice leaves nothing to choose.
                ([only], _) if !may_abstain => {
                    record(s, ctx, on, p, by, only.clone(), secretly);
                }
                (_, Ballot::Objects { up_to_one, .. }) => {
                    ctx.last_chosen.clear();
                    queue.push_front(then(VoteStep::Record(p)));
                    return Some((
                        by,
                        EffectChoice::ChooseObjects {
                            count: 1,
                            candidates: options
                                .iter()
                                .filter_map(|o| match o {
                                    VoteFor::Object(id) => Some(*id),
                                    _ => None,
                                })
                                .collect(),
                            per_type: false,
                            up_to: *up_to_one,
                            together: vec![],
                            add_to_chosen: false,
                            counter: None,
                            counter_removed: false,
                            chosen_for: ChosenFor::Vote { voter: p, secretly },
                            wanted: None,
                        },
                    ));
                }
                _ => {
                    return Some((
                        by,
                        EffectChoice::Vote {
                            voter: p,
                            on: on.clone(),
                            options,
                            secretly,
                        },
                    ));
                }
            }
        }
        VoteStep::Record(p) => {
            let by = chooser(s, p);
            for id in std::mem::take(&mut ctx.last_chosen) {
                record(s, ctx, on, p, by, VoteFor::Object(id), secretly);
            }
        }
        VoteStep::End => {
            // Rule 701.20a: every player sees the secret votes now.
            for vote in &mut ctx.votes {
                vote.secret = false;
            }
            if secretly {
                for vote in ctx.votes.clone() {
                    log_vote(s, on, &vote);
                }
            }
            // With nothing to vote for, nobody voted.
            if s.players_in_game()
                .collect::<Vec<_>>()
                .into_iter()
                .any(|p| !choices(s, ctx, on, p).is_empty())
            {
                triggers::fire(
                    s,
                    GameEvent::PlayersFinishedVoting {
                        votes: ctx.votes.clone(),
                    },
                );
            }
        }
    }
    None
}

/// `voter`'s vote is cast.
pub(crate) fn record(
    s: &mut GameState,
    ctx: &mut ResolutionContext,
    on: &Ballot,
    voter: PlayerId,
    chosen_by: PlayerId,
    vote: VoteFor,
    secret: bool,
) {
    let vote = Vote {
        voter,
        chosen_by,
        vote,
        secret,
    };
    if secret {
        s.log(msg!("log-votes-secretly", player = s.player_arg(voter)));
    } else {
        log_vote(s, on, &vote);
    }
    ctx.votes.push(vote);
}

fn log_vote(s: &mut GameState, on: &Ballot, vote: &Vote) {
    let choice: Arg = match (&vote.vote, on) {
        (VoteFor::Choice(i), Ballot::Choices(all)) => match all.get(*i) {
            Some(c) => c.arg(),
            None => return,
        },
        (VoteFor::Choice(_), _) => return,
        (VoteFor::Player(p), _) => s.player_arg(*p),
        (VoteFor::Object(id), _) => s.name_arg(*id),
    };
    s.log(msg!(
        "log-votes",
        player = s.player_arg(vote.voter),
        choice = choice
    ));
}

/// Rule 701.38: how many of the votes are for `what`.
pub(crate) fn count(s: &GameState, ctx: &ResolutionContext, what: &VotesFor) -> i32 {
    let votes = &ctx.votes;
    (match what {
        VotesFor::Choice(i) => votes
            .iter()
            .filter(|v| v.vote == VoteFor::Choice(*i))
            .count(),
        VotesFor::Player(who) => {
            let them = crate::engine::resolve::players(s, ctx, *who);
            votes
                .iter()
                .filter(|v| matches!(&v.vote, VoteFor::Player(p) if them.contains(p)))
                .count()
        }
        VotesFor::Objects(what) => {
            let them = crate::engine::resolve::object_ids(s, ctx, what);
            votes
                .iter()
                .filter(|v| matches!(&v.vote, VoteFor::Object(id) if them.contains(id)))
                .count()
        }
        VotesFor::Most => most(votes),
    }) as i32
}

fn most(votes: &[Vote]) -> usize {
    votes
        .iter()
        .map(|v| votes.iter().filter(|w| w.vote == v.vote).count())
        .max()
        .unwrap_or(0)
}

/// The objects that got votes, or with `most` those with the most votes or
/// tied for most, in the order they were first voted for.
pub(crate) fn voted_for(votes: &[Vote], only_most: bool) -> Vec<ObjectId> {
    let most = most(votes);
    let mut out = vec![];
    for v in votes {
        if let VoteFor::Object(id) = v.vote
            && !out.contains(&id)
            && (!only_most || votes.iter().filter(|w| w.vote == v.vote).count() == most)
        {
            out.push(id);
        }
    }
    out
}

/// "Each opponent who voted for a choice you voted for" (`for_yours`) or
/// "... you didn't vote for".
pub(crate) fn opponents_voting(
    votes: &[Vote],
    you: PlayerId,
    opponents: Vec<PlayerId>,
    for_yours: bool,
) -> Vec<PlayerId> {
    let yours = |v: &VoteFor| votes.iter().any(|w| w.voter == you && w.vote == *v);
    opponents
        .into_iter()
        .filter(|p| {
            votes
                .iter()
                .any(|v| v.voter == *p && yours(&v.vote) == for_yours)
        })
        .collect()
}
