//! What a pending decision asks for, in one form for every decision
//! ([`request`]): who answers, the words, and one of a few kinds of answer
//! with the legal ones and their limits. A client that can show each
//! [`Asked`] can answer any decision, a new one included.

use super::costs::{CostChoice, CostChoiceKind, tappable_artifacts_and_creatures};
use super::decision_words::cards;
use super::decisions::{choice_labels, choice_order, pending_description};
use super::stack::{StackItemView, asking};
use crate::ability::EnterChoiceKind;
use crate::action::{BlockDeclaration, GameAction};
use crate::card::CardType;
use crate::engine::resolve::choices::{IfAble, cast_if_able};
use crate::i18n::tr;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::{Color, ManaType};
use crate::state::{Decision, DecisionDescription, EffectChoice, FoundCard, GameState, UntapLimit};
use crate::subtypes::{CREATURE_TYPES, LAND_TYPES, PLANESWALKER_TYPES};
use crate::target::{Target, TargetSpec, Together};
use serde::Serialize;

/// The pending decision as a request to one player.
#[derive(Clone, Debug, PartialEq, Serialize, schemars::JsonSchema)]
pub struct Request {
    pub player: PlayerId,
    /// Rule 724.5: the player controlling that one, who answers for them
    /// (the answer still names `player`); `None` when they answer
    /// themselves.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decided_by: Option<PlayerId>,
    /// The request in words, addressed to that player
    /// (`queries::pending_description`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<DecisionDescription>,
    /// What it's about, to show with it: the permanent entering, the card
    /// put on the top or bottom, the source of the effect or ability that
    /// asks. Empty when it's about nothing in particular.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub about: Vec<ObjectId>,
    /// The spell or ability that asks it, when it isn't on the stack: the
    /// triggered ability being put there (rule 603.3), or what's resolving
    /// (608.2). Its `index` is the place above every one that's there. What
    /// it's from may be in another zone by now, or nowhere (603.7d): its
    /// card and its words are here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asker: Option<StackItemView>,
    /// Cards the player is looking at that aren't among the answers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub looked: Vec<ObjectId>,
    /// What this player's earlier answers to the same choice already took,
    /// one at a time: the cards found or revealed so far.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub so_far: Vec<Shown>,
    pub asked: Asked,
}

/// What a request asks for: each kind says what is legal and which action
/// answers it.
#[derive(Clone, Debug, PartialEq, Serialize, schemars::JsonSchema)]
pub enum Asked {
    /// Objects, each at most once: `ChooseObjects` naming between `min` and
    /// `max` of `from`, or none if `or_none`. When `ordered`, the order they
    /// are named in matters (the first is the highest).
    Objects {
        from: Vec<ObjectId>,
        min: usize,
        max: usize,
        or_none: bool,
        ordered: bool,
        /// What the named ones must also satisfy together.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        limits: Vec<Limit>,
    },
    /// One of a list: `ChooseOption` with one of `options`, in the order to
    /// show them; `labels[option]` is its words (empty when the option is an
    /// object, a player or a card that `shows` lists by option).
    Option {
        options: Vec<usize>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        labels: Vec<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        shows: Vec<Shown>,
    },
    /// One or more of a list: `ChooseOption` with the sum of 2^i over each
    /// chosen label i, at least one.
    Several { labels: Vec<String> },
    /// One of these words: `ChooseName` with one of `names`; `labels[i]` is
    /// `names[i]` as shown.
    Name {
        names: Vec<String>,
        labels: Vec<String>,
    },
    /// The name of a card of this kind (rule 201.4): `ChooseName`.
    CardName { kind: EnterChoiceKind },
    /// A number: `ChooseOption` with one from `min` to `max` (any number up
    /// from `min` if there's no `max`), or 0 if `or_zero`.
    Number {
        min: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max: Option<u32>,
        or_zero: bool,
        /// What 0 means, for a button, when it isn't an amount ("Let it
        /// stand").
        #[serde(default, skip_serializing_if = "Option::is_none")]
        zero_label: Option<String>,
    },
    /// A division of `amount` among some of `among`, each at most as much as
    /// listed with it.
    Division {
        among: Vec<(Target, u32)>,
        amount: u32,
        answer: DivisionAnswer,
    },
    /// Rule 510.1c: `amount` of combat damage divided with
    /// `AssignCombatDamage` among creatures (each with the damage that's
    /// lethal to it) and, once each has that, `trample_to` (702.19b); or all
    /// of it to `as_though_unblocked`; or divided in any way among
    /// `divided_among`, or all to one of those when `undivided`.
    CombatDamage {
        amount: u32,
        among: Vec<(ObjectId, u32)>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        trample_to: Option<Target>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        as_though_unblocked: Option<Target>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        divided_among: Vec<Target>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        undivided: bool,
        /// Rule 702.19c: once `trample_to` (a planeswalker) has this much,
        /// the rest may go to this player.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        over_planeswalker: Option<(u32, Target)>,
    },
    /// Targets: `ChooseTargets` with one for each of `specs`
    /// (`queries::target_options` of the pending decision lists the legal
    /// ones).
    Targets {
        specs: Vec<TargetSpec>,
        /// Rules 115.7d / 707.10c: the targets it has now, which this answer
        /// leaves as they are; `None` when there are none to keep, or they
        /// must change (115.7a).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        keep: Option<Vec<Target>>,
    },
    /// Any number of these players and permanents, each at most once:
    /// `ChooseTargets`.
    AnyOf { among: Vec<Target> },
    /// A cost to pay with `PayCost`, or not to (`PayCost` with no payment).
    Payment {
        /// What the payment names besides mana, as for a spell's costs
        /// (`CastInfo::costs`).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        costs: Vec<CostChoice>,
        /// Rule 118.12: it may be paid any number of times
        /// (`Payment::times`, at least 1).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        any_number_of_times: bool,
        /// Rule 702.132a: and at most this many times.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        most_times: Option<u32>,
        /// Rules 107.1c / 107.3: its mana has an X: the mana of the sources
        /// named beyond the rest of the cost.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        has_x: bool,
    },
    /// A spell to cast (`CastSpell`, one of `cards`; `queries::pending_cast`
    /// says how) or a land to play (`PlayLand`, one of `lands`), or, if
    /// `may_decline`, neither (`ChooseOption` 0).
    Play {
        cards: Vec<ObjectId>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        lands: Vec<ObjectId>,
        may_decline: bool,
        /// Rule 712.8a: the card is cast transformed: it's shown by its back
        /// face.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        transformed: bool,
    },
    /// A mana ability of one of `permanents` to activate
    /// (`ActivateAbility`), or, if `may_stop`, none (`ChooseOption` 0).
    ManaAbility {
        permanents: Vec<ObjectId>,
        may_stop: bool,
    },
    /// Rule 508.1: `DeclareAttackers` (`queries::attack_options`).
    Attackers,
    /// Rule 509.1: `DeclareBlockers`.
    Blockers {
        /// Whose creatures block: the player asked, unless an effect has
        /// them choose another player's blocks.
        defending: PlayerId,
        /// Rules 509.1d-f: blocks another player chose, which have a cost:
        /// exactly these are declared and paid for, or none.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        proposed: Vec<BlockDeclaration>,
    },
    /// Rule 103.5: `KeepHand`, or `Mulligan` if `may_mulligan` (not once a
    /// hand would be of no cards).
    Mulligan {
        may_mulligan: bool,
        /// Rule 103.5b: the cards in hand that let their owner do something
        /// else first, each used with `ChooseObjects` naming it alone
        /// ("exile all the cards from your hand, then draw that many
        /// cards"), after which the same is asked again.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        instead: Vec<ObjectId>,
    },
}

/// How an [`Asked::Division`] is answered.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub enum DivisionAnswer {
    /// `ChooseObjects`, naming each once for each 1 it gets.
    Objects,
    /// `ChooseTargets`, naming each once for each 1 it gets.
    Targets,
}

/// What an option of [`Asked::Option`] stands for, when it isn't words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub enum Shown {
    Object(ObjectId),
    Player(PlayerId),
    /// A card outside the game, by its index in its owner's `sideboard`.
    Outside(PlayerId, usize),
    /// A pile of cards (rule 700.3).
    Pile(Vec<ObjectId>),
    /// A type of mana.
    Mana(ManaType),
    /// None of the others.
    Nothing,
}

/// What the objects of an answer must satisfy together.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub enum Limit {
    /// At most so many of these.
    AtMost(UntapLimit),
    /// Rule 608.2d: a requirement on all of them.
    Together(Together),
    /// `count` of each permanent type among the candidates (all of that
    /// type, if fewer): one with several types is chosen for any of them, or
    /// for all.
    OfEachPermanentType { count: usize },
    /// Rule 502.3: one type is chosen from each list, and only permanents
    /// with every chosen type untap.
    OfChosenTypes(Vec<Vec<CardType>>),
    /// Named unless another limit or a chosen type keeps them out.
    Required(Vec<ObjectId>),
    /// Rules 508.1c-d: attacking, they obey the restrictions, and as many
    /// requirements as can be obeyed.
    LegalAttack,
}

impl Asked {
    /// Whether `action` is one of the answers this asks for, as far as the
    /// kinds and limits listed here say. What they leave to other queries
    /// (targets, casts, payments, blocks) isn't judged: `apply` does.
    pub fn allows(&self, action: &GameAction) -> bool {
        use GameAction as A;
        let once = |objects: &[ObjectId]| {
            let mut seen = objects.to_vec();
            seen.sort();
            seen.dedup();
            seen.len() == objects.len()
        };
        let each_at_most = |among: &[(Target, u32)], named: &[Target]| {
            named.iter().all(|t| {
                let times = named.iter().filter(|n| *n == t).count();
                among
                    .iter()
                    .any(|(a, most)| a == t && times <= *most as usize)
            })
        };
        match (self, action) {
            (
                Asked::Objects {
                    from,
                    min,
                    max,
                    or_none,
                    ..
                },
                A::ChooseObjects { objects, .. },
            ) => {
                let n = objects.len();
                once(objects)
                    && objects.iter().all(|o| from.contains(o))
                    && ((*min <= n && n <= *max) || (n == 0 && *or_none))
            }
            (Asked::Option { options, .. }, A::ChooseOption { option, .. }) => {
                options.contains(option)
            }
            (Asked::Several { labels }, A::ChooseOption { option, .. }) => {
                *option > 0 && *option < 1 << labels.len()
            }
            (Asked::Name { names, .. }, A::ChooseName { name, .. }) => {
                names.iter().any(|n| n.eq_ignore_ascii_case(name.trim()))
            }
            (Asked::CardName { .. }, A::ChooseName { .. }) => true,
            (
                Asked::Number {
                    min, max, or_zero, ..
                },
                A::ChooseOption { option, .. },
            ) => {
                (*option >= *min as usize && max.is_none_or(|m| *option <= m as usize))
                    || (*or_zero && *option == 0)
            }
            (
                Asked::Division {
                    among,
                    amount,
                    answer: DivisionAnswer::Objects,
                },
                A::ChooseObjects { objects, .. },
            ) => {
                let named: Vec<Target> = objects.iter().map(|o| Target::Object(*o)).collect();
                named.len() == *amount as usize && each_at_most(among, &named)
            }
            (
                Asked::Division {
                    among,
                    amount,
                    answer: DivisionAnswer::Targets,
                },
                A::ChooseTargets { targets, .. },
            ) => targets.len() == *amount as usize && each_at_most(among, targets),
            (Asked::AnyOf { among }, A::ChooseTargets { targets, .. }) => {
                let each: Vec<(Target, u32)> = among.iter().map(|t| (*t, 1)).collect();
                each_at_most(&each, targets)
            }
            (
                Asked::Play {
                    may_decline: true, ..
                },
                A::ChooseOption { option: 0, .. },
            )
            | (Asked::ManaAbility { may_stop: true, .. }, A::ChooseOption { option: 0, .. })
            | (Asked::CombatDamage { .. }, A::AssignCombatDamage { .. })
            | (Asked::Targets { .. }, A::ChooseTargets { .. })
            | (Asked::Payment { .. }, A::PayCost { .. })
            | (Asked::Play { .. }, A::CastSpell { .. })
            | (Asked::ManaAbility { .. }, A::ActivateAbility { .. })
            | (Asked::Attackers, A::DeclareAttackers { .. })
            | (Asked::Blockers { .. }, A::DeclareBlockers { .. })
            | (Asked::Mulligan { .. }, A::KeepHand { .. })
            | (
                Asked::Mulligan {
                    may_mulligan: true, ..
                },
                A::Mulligan { .. },
            ) => true,
            (Asked::Mulligan { instead, .. }, A::ChooseObjects { objects, .. }) => {
                matches!(objects.as_slice(), [card] if instead.contains(card))
            }
            (Asked::Play { lands, .. }, A::PlayLand { .. }) => !lands.is_empty(),
            _ => false,
        }
    }

    /// Whether [`Asked::allows`] says all there is to say about `action`:
    /// nothing is left for `apply` to refuse.
    pub fn settles(&self, action: &GameAction) -> bool {
        match self {
            Asked::Objects { limits, .. } => limits.is_empty(),
            Asked::Option { .. }
            | Asked::Several { .. }
            | Asked::Name { .. }
            | Asked::Division { .. }
            | Asked::AnyOf { .. }
            | Asked::Mulligan { .. } => true,
            Asked::Number { max, .. } => max.is_some(),
            Asked::Play { .. } | Asked::ManaAbility { .. } => {
                matches!(action, GameAction::ChooseOption { .. })
            }
            Asked::CardName { .. }
            | Asked::CombatDamage { .. }
            | Asked::Targets { .. }
            | Asked::Payment { .. }
            | Asked::Attackers
            | Asked::Blockers { .. } => false,
        }
    }
}

/// The pending decision as a request, written from the whole state; `None`
/// when no decision is pending.
pub fn request(state: &GameState) -> Option<Request> {
    let decision = state.pending.as_ref()?;
    Some(Request {
        player: decision.player(),
        decided_by: Some(state.decides_for(decision.player())).filter(|p| *p != decision.player()),
        words: pending_description(state),
        about: about(state, decision),
        asker: asking(state, Some(decision.player())),
        looked: looked(decision),
        so_far: so_far(decision),
        asked: asked_by(state, decision),
    })
}

/// [`Request::about`].
fn about(state: &GameState, decision: &Decision) -> Vec<ObjectId> {
    use Decision as D;
    use EffectChoice as C;
    // What the resolving spell or ability is from.
    let resolving = || {
        let asks = super::printed::what_asks(state);
        asks.map(|a| a.source).into_iter().collect()
    };
    let objects: Vec<ObjectId> = match decision {
        D::Mulligan { .. }
        | D::PutOnBottom { .. }
        | D::DeclareAttackers { .. }
        | D::DeclareBlockers { .. }
        | D::Discard { .. }
        | D::LegendRule { .. }
        | D::ChooseAttackers { .. }
        | D::DivideBlockers { .. }
        | D::UntapStep { .. }
        | D::OpeningHand { .. }
        | D::OrderLibraryCards { .. }
        | D::OrderGraveyardCards { .. } => vec![],
        D::AssignCombatDamage { attacker, .. } => vec![*attacker],
        // Rule 700.2e: the spell being cast.
        D::TriggerTargets {
            spell: Some(spell), ..
        } => vec![*spell],
        // Rule 603.3: the ability being put on the stack.
        D::TriggerTargets { .. } | D::TriggerMode { .. } => state
            .pending_triggers
            .first()
            .map(|t| t.source)
            .into_iter()
            .collect(),
        D::EnterChoice { object, .. }
        | D::EnterAsCopy { object, .. }
        | D::EnterChooseObject { object, .. }
        | D::EnterExiling { object, .. }
        | D::EnterSacrificing { object, .. }
        | D::EnterRevealing { object, .. }
        | D::EnterOnlyIf { object, .. }
        | D::ChoosePlayer { object, .. }
        | D::ChooseEnchanted { object, .. }
        | D::ChooseSector { object, .. }
        | D::OptionalReplacement { object, .. } => vec![*object],
        D::MaySkipStep { source, .. }
        | D::MaySkipTurn { source, .. }
        | D::ChooseTargetOfOpponentsChoice { source, .. }
        | D::ChooseManaForChosenPlayer { source, .. }
        | D::OptionalRedirection { source, .. }
        | D::ReplacementEffectChoice { source, .. } => vec![*source],
        D::Miracle { card, .. } | D::RevealDrawn { card, .. } => vec![*card],
        D::DiceRolled { options, .. } => {
            use crate::mechanics::dice::RollOption as R;
            let mut sources: Vec<ObjectId> = options
                .iter()
                .filter_map(|o| match o {
                    R::Change { source, .. } | R::Exchange { source, .. } => Some(*source),
                    R::Keep | R::Ignore { .. } | R::Reroll { .. } => None,
                })
                .collect();
            sources.sort();
            sources.dedup();
            match sources.is_empty() {
                true => resolving(),
                false => sources,
            }
        }
        D::ChooseSpellMode { spell, .. }
        | D::Assist { spell, .. }
        | D::PayAssisted { spell, .. } => vec![*spell],
        D::PreventionShieldChoice { recipient, .. } => match recipient {
            Target::Object(o) => vec![*o],
            Target::Player(_) | Target::Unchosen => vec![],
        },
        D::ShieldRecipientChoice { .. } => vec![],
        D::PreventionDivisionChoice {
            prevention, source, ..
        }
        | D::OptionalPreventionChoice {
            prevention, source, ..
        } => vec![*prevention, *source],
        D::EffectChoice { choice, .. } => match choice {
            C::TopOrBottom { card, .. } => vec![*card],
            C::MutateOver { card, creature } => vec![*card, *creature],
            C::ApplyReplacement { source, .. } | C::DivideDamage { source, .. } => vec![*source],
            C::CounterKind { object, .. } => vec![*object],
            C::RemoveCounters {
                from: Target::Object(o),
                ..
            } => vec![*o],
            _ => resolving(),
        },
    };
    objects
        .into_iter()
        .filter(|o| state.object(*o).is_some())
        .collect()
}

/// [`Request::looked`].
fn looked(decision: &Decision) -> Vec<ObjectId> {
    match decision {
        Decision::EnterChoice { looked, .. } => looked.clone(),
        _ => match decision.effect_choice() {
            Some((
                _,
                EffectChoice::ChooseCards {
                    candidates, looked, ..
                },
            )) => looked
                .iter()
                .copied()
                .filter(|c| !candidates.contains(c))
                .collect(),
            _ => vec![],
        },
    }
}

/// [`Request::so_far`].
fn so_far(decision: &Decision) -> Vec<Shown> {
    let Some((_, choice)) = decision.effect_choice() else {
        return vec![];
    };
    match choice {
        EffectChoice::RevealFromOutsideGame {
            player, revealed, ..
        } => outside(*player, revealed).collect(),
        EffectChoice::SearchWithOutsideGame { player, found, .. } => found_cards(*player, found),
        EffectChoice::ChooseFoundCards { player, picked, .. } => found_cards(*player, picked),
        _ => vec![],
    }
}

/// Cards found in `player`'s library or graveyard, or outside the game.
fn found_cards(player: PlayerId, found: &[FoundCard]) -> Vec<Shown> {
    let card = |card: &FoundCard| match card {
        FoundCard::Library(o) | FoundCard::Graveyard(o) => Shown::Object(*o),
        FoundCard::Outside(i) => Shown::Outside(player, *i),
    };
    found.iter().map(card).collect()
}

/// [`request`] as `viewer` may see it: for anyone but the deciding player,
/// written from their view of the game (`GameState::view_for`), so it names
/// nothing hidden from them.
pub fn request_for(state: &GameState, viewer: Option<PlayerId>) -> Option<Request> {
    match (viewer, &state.pending) {
        (Some(v), Some(d)) if state.decides_for(d.player()) != v => request(&state.view_for(v)),
        _ => request(state),
    }
}

/// Exactly `count` of `from` (all of them, if fewer).
fn exactly(from: &[ObjectId], count: usize) -> Asked {
    let n = count.min(from.len());
    between(from, n, n)
}

/// Any number of `from`.
fn any_number(from: &[ObjectId]) -> Asked {
    between(from, 0, from.len())
}

/// Between `min` and `max` of `from`, or as near as there are.
fn between(from: &[ObjectId], min: usize, max: usize) -> Asked {
    Asked::Objects {
        from: from.to_vec(),
        min: min.min(from.len()),
        max: max.min(from.len()),
        or_none: false,
        ordered: false,
        limits: vec![],
    }
}

/// All of `from`, in an order.
fn order(from: &[ObjectId]) -> Asked {
    exactly(from, from.len()).ordered()
}

impl Asked {
    fn ordered(mut self) -> Asked {
        if let Asked::Objects { ordered, .. } = &mut self {
            *ordered = true;
        }
        self
    }

    fn or_none(mut self, yes: bool) -> Asked {
        if let Asked::Objects { or_none, .. } = &mut self {
            *or_none = yes;
        }
        self
    }

    fn with(mut self, limit: impl IntoIterator<Item = Limit>) -> Asked {
        if let Asked::Objects { limits, .. } = &mut self {
            limits.extend(limit);
        }
        self
    }
}

/// One of the options the decision's words label (`choice_labels`), or of
/// `count` options when it labels none.
fn labelled(state: &GameState, count: usize) -> Asked {
    let labels = choice_labels(state);
    let worded = !labels.is_empty() && labels.iter().all(|l| !l.is_empty());
    let options = match worded {
        true => choice_order(state),
        false => (0..count).collect(),
    };
    Asked::Option {
        options,
        labels,
        shows: vec![],
    }
}

/// One of the options listed in `options`.
fn available(state: &GameState, options: Vec<usize>) -> Asked {
    Asked::Option {
        options,
        labels: choice_labels(state),
        shows: vec![],
    }
}

/// Option i is `shows[i]`.
fn shown(state: &GameState, shows: Vec<Shown>) -> Asked {
    Asked::Option {
        options: (0..shows.len()).collect(),
        labels: choice_labels(state),
        shows,
    }
}

/// One of `names`.
fn name<'a>(names: impl IntoIterator<Item = &'a str>) -> Asked {
    let names: Vec<String> = names.into_iter().map(String::from).collect();
    Asked::Name {
        labels: names.iter().map(|n| crate::i18n::subtype(n)).collect(),
        names,
    }
}

/// A creature type (rule 205.3m) other than these.
fn creature_type(other_than: &[String]) -> Asked {
    name(
        CREATURE_TYPES
            .iter()
            .copied()
            .filter(|t| !other_than.iter().any(|o| o == t)),
    )
}

const BASIC_LAND_TYPES: [&str; 5] = ["Plains", "Island", "Swamp", "Mountain", "Forest"];

/// What the pending decision asks for (as [`request`], without the words).
pub fn asked(state: &GameState) -> Option<Asked> {
    Some(asked_by(state, state.pending.as_ref()?))
}

fn asked_by(state: &GameState, decision: &Decision) -> Asked {
    use Decision as D;
    match decision {
        D::Mulligan { player } => Asked::Mulligan {
            may_mulligan: crate::engine::mulligan::may_mulligan(state, *player),
            instead: crate::engine::mulligan::instead_of_deciding(state, *player),
        },
        D::DeclareAttackers { .. } => Asked::Attackers,
        D::DeclareBlockers {
            player,
            defending,
            proposed,
        } => Asked::Blockers {
            defending: defending.unwrap_or(*player),
            proposed: proposed.clone(),
        },
        D::PutOnBottom { player, count } | D::Discard { player, count } => {
            exactly(&state.player(*player).hand, *count)
        }
        D::AssignCombatDamage {
            amount,
            blockers,
            trample_to,
            as_though_unblocked,
            divided_among,
            undivided,
            over_planeswalker,
            ..
        } => Asked::CombatDamage {
            amount: *amount,
            among: blockers.clone(),
            trample_to: *trample_to,
            as_though_unblocked: *as_though_unblocked,
            divided_among: divided_among.clone(),
            undivided: *undivided,
            over_planeswalker: *over_planeswalker,
        },
        D::DivideBlockers { player, .. } => Asked::Blockers {
            defending: *player,
            proposed: vec![],
        },
        D::ChooseAttackers { candidates, .. } => Asked::Objects {
            from: candidates.clone(),
            min: 0,
            max: candidates.len(),
            or_none: false,
            ordered: false,
            limits: vec![Limit::LegalAttack],
        },
        D::LegendRule { candidates, .. } | D::ChooseEnchanted { candidates, .. } => {
            exactly(candidates, 1)
        }
        D::EffectChoice { choice, .. } | D::ReplacementEffectChoice { choice, .. } => {
            asked_by_effect(state, decision.player(), choice)
        }
        D::TriggerTargets { specs, .. } => Asked::Targets {
            specs: specs.clone(),
            keep: None,
        },
        D::TriggerMode {
            available: modes,
            choose_none,
            ..
        } => available(state, modes.iter().chain(choose_none).copied().collect()),
        D::EnterChoice { kind, options, .. } => entering(state, decision, *kind, options),
        D::EnterAsCopy { candidates, .. } => between(candidates, 0, 1),
        D::MaySkipStep { .. }
        | D::MaySkipTurn { .. }
        | D::Miracle { .. }
        | D::RevealDrawn { .. }
        | D::OptionalReplacement { .. }
        | D::OptionalRedirection { .. }
        | D::OptionalPreventionChoice { .. } => labelled(state, 2),
        D::UntapStep {
            candidates,
            optional,
            limits,
            chosen_types,
            ..
        } => {
            let required: Vec<ObjectId> = candidates
                .iter()
                .copied()
                .filter(|c| !optional.contains(c))
                .collect();
            any_number(candidates)
                .with(limits.iter().cloned().map(Limit::AtMost))
                .with(
                    (!chosen_types.is_empty()).then(|| Limit::OfChosenTypes(chosen_types.clone())),
                )
                .with((!required.is_empty()).then_some(Limit::Required(required)))
        }
        D::EnterChooseObject {
            candidates,
            optional,
            count,
            any_number: any,
            ..
        } => match any {
            true => any_number(candidates),
            false => exactly(candidates, *count as usize).or_none(*optional),
        },
        D::EnterExiling {
            candidates,
            max,
            min,
            ..
        } => between(
            candidates,
            *min as usize,
            max.map_or(candidates.len(), |m| m as usize),
        ),
        D::EnterSacrificing { candidates, .. } | D::EnterRevealing { candidates, .. } => {
            any_number(candidates)
        }
        D::EnterOnlyIf {
            candidates,
            count,
            optional,
            ..
        } => exactly(candidates, *count as usize).or_none(*optional),
        D::ChoosePlayer { candidates, .. } => shown(
            state,
            candidates.iter().map(|p| Shown::Player(*p)).collect(),
        ),
        D::ChooseSpellMode {
            available: modes, ..
        } => available(state, modes.clone()),
        // Rule 702.132a.
        D::Assist { generic, .. } => Asked::Payment {
            costs: vec![],
            any_number_of_times: true,
            most_times: Some(*generic),
            has_x: false,
        },
        D::PayAssisted { .. } => Asked::Payment {
            costs: vec![],
            any_number_of_times: false,
            most_times: None,
            has_x: false,
        },
        D::ChooseTargetOfOpponentsChoice { candidates, .. } => shown(
            state,
            candidates
                .iter()
                .map(|t| match t {
                    Target::Object(o) => Shown::Object(*o),
                    Target::Player(p) => Shown::Player(*p),
                    _ => Shown::Nothing,
                })
                .collect(),
        ),
        D::ChooseManaForChosenPlayer { options, .. } => labelled(state, options.len()),
        D::DiceRolled { options, .. } => labelled(state, options.len()),
        D::ChooseSector { .. } => labelled(state, crate::mechanics::sector::Sector::ALL.len()),
        D::OpeningHand {
            candidates,
            exiling_for,
            ..
        } => match exiling_for.is_empty() {
            true => any_number(candidates),
            false => exactly(
                candidates,
                exiling_for.iter().map(|(_, n)| *n as usize).sum(),
            ),
        },
        D::PreventionShieldChoice {
            sources, amount, ..
        } => Asked::Division {
            among: sources
                .iter()
                .map(|(o, n)| (Target::Object(*o), *n))
                .collect(),
            amount: *amount,
            answer: DivisionAnswer::Objects,
        },
        D::ShieldRecipientChoice {
            recipients, amount, ..
        }
        | D::PreventionDivisionChoice {
            recipients, amount, ..
        } => Asked::Division {
            among: recipients.clone(),
            amount: *amount,
            answer: DivisionAnswer::Targets,
        },
        D::OrderLibraryCards { cards, .. } | D::OrderGraveyardCards { cards, .. } => order(cards),
    }
}

/// `Decision::EnterChoice`.
fn entering(
    state: &GameState,
    decision: &Decision,
    kind: EnterChoiceKind,
    options: &[String],
) -> Asked {
    use EnterChoiceKind as K;
    match kind {
        // Rule 614.12a: "choose [color] or [color]", answered as any color
        // is: its place among the five.
        K::Color if !options.is_empty() => available(
            state,
            (0..Color::ALL.len())
                .filter(|i| Color::ALL[*i].is_named_among(options))
                .collect(),
        ),
        _ if !options.is_empty() => Asked::Name {
            names: options.to_vec(),
            labels: choice_labels(state),
        },
        K::CreatureType => creature_type(&[]),
        K::LandType => name(LAND_TYPES.iter().copied()),
        K::BasicLandType | K::SecondBasicLandType => name(BASIC_LAND_TYPES),
        K::CardName
        | K::NonlandCardName
        | K::LandCardName
        | K::CreatureCardName
        | K::ArtifactCardName
        | K::NonbasicLandCardName
        | K::NotBasicLandCardName
        | K::SecondCardName
        | K::NonartifactNonlandCardName
        | K::NoncreatureNonlandCardName => Asked::CardName { kind },
        // Rule 119.4: at most the life they have.
        K::PayAnyLife | K::PayLifeUpTo { .. } => Asked::Number {
            min: 0,
            max: Some(crate::engine::zones::most_life_to_pay(
                state,
                decision.player(),
                kind,
            )),
            or_zero: false,
            zero_label: None,
        },
        K::Number { min, max } => Asked::Number {
            min,
            max,
            or_zero: false,
            zero_label: None,
        },
        _ => labelled(state, 2),
    }
}

/// `Decision::EffectChoice` and `ReplacementEffectChoice`.
fn asked_by_effect(state: &GameState, player: PlayerId, choice: &EffectChoice) -> Asked {
    use EffectChoice as C;
    match choice {
        C::Discard {
            count,
            optional,
            up_to,
            ..
        } => {
            let hand = &state.player(player).hand;
            match up_to {
                true => between(hand, 0, *count),
                false => exactly(hand, *count).or_none(*optional),
            }
        }
        C::DiscardToLibrary { discarded, .. } => any_number(discarded).ordered(),
        C::SacrificeOrDiscard { candidates, .. } | C::Behold { candidates, .. } => {
            between(candidates, 0, 1)
        }
        C::Blight {
            candidates,
            optional,
            ..
        } => exactly(candidates, 1).or_none(*optional),
        C::Sacrifice {
            count,
            candidates,
            optional,
            ..
        } => exactly(candidates, *count).or_none(*optional),
        C::TapAnyNumber { candidates, .. } => any_number(candidates),
        C::CastCopy { copy, .. } => play(&[*copy], &[]),
        C::CastOneOfCopies { copies, .. } => play(copies, &[]),
        C::CastAnyOf { cards, lands, .. } => play(cards, lands),
        C::CastIfAble {
            card,
            or,
            optional,
            transformed,
            land,
            mana_from,
            ..
        } => Asked::Play {
            transformed: *transformed,
            cards: std::iter::once(card).chain(or).copied().collect(),
            lands: if *land { vec![*card] } else { vec![] },
            may_decline: *optional
                || cast_if_able(state, *card, *land, mana_from.as_ref()) != IfAble::Must,
        },
        C::Untap {
            candidates, max, ..
        } => between(candidates, 0, *max),
        C::NewTargets {
            specs,
            current,
            must_change,
            ..
        } => Asked::Targets {
            specs: specs.clone(),
            keep: (!must_change).then(|| current.clone()),
        },
        C::SeparatePiles { cards, .. } => any_number(cards),
        C::GrantPlay {
            candidates, max, ..
        } => between(candidates, 1, *max),
        C::ChooseObjects {
            candidates,
            count,
            per_type,
            up_to,
            together,
            ..
        } => match per_type {
            true => any_number(candidates).with([Limit::OfEachPermanentType { count: *count }]),
            false => between(candidates, if *up_to { 0 } else { *count }, *count),
        }
        .with(together.iter().cloned().map(Limit::Together)),
        C::Scry { looked } | C::Fateseal { looked } => any_number(looked).ordered(),
        C::Surveil { looked } => any_number(looked).ordered(),
        C::ChooseCards {
            min,
            max,
            candidates,
            together,
            ..
        } => between(candidates, *min, *max)
            .ordered()
            .with(together.iter().cloned().map(Limit::Together)),
        C::FromOutsideGame {
            player,
            candidates,
            objects,
            ..
        } => shown(
            state,
            outside(*player, candidates)
                .chain(objects.iter().map(|o| Shown::Object(*o)))
                .chain([Shown::Nothing])
                .collect(),
        ),
        C::RevealFromOutsideGame {
            player,
            candidates,
            revealed,
            ..
        } => shown(
            state,
            outside(*player, candidates)
                .chain(revealed.is_empty().then_some(Shown::Nothing))
                .collect(),
        ),
        C::ChooseRevealedFromOutsideGame { player, revealed } => {
            shown(state, outside(*player, revealed).collect())
        }
        C::SearchWithOutsideGame {
            player,
            library,
            outside: cards,
            graveyard,
            found,
            ..
        } => {
            let objects = |ids: &[ObjectId]| -> Vec<Shown> {
                ids.iter().map(|o| Shown::Object(*o)).collect()
            };
            shown(
                state,
                objects(library)
                    .into_iter()
                    .chain(outside(*player, cards))
                    .chain(objects(graveyard))
                    .chain(found.is_empty().then_some(Shown::Nothing))
                    .collect(),
            )
        }
        C::ChooseFoundCards { player, found, .. } => shown(state, found_cards(*player, found)),
        C::AttackTarget { options, .. } => shown(
            state,
            options
                .iter()
                .map(|t| match t {
                    crate::object::AttackTarget::Player(p) => Shown::Player(*p),
                    crate::object::AttackTarget::Planeswalker(o)
                    | crate::object::AttackTarget::Battle(o) => Shown::Object(*o),
                    crate::object::AttackTarget::Nothing { .. } => Shown::Nothing,
                })
                .collect(),
        ),
        C::Fight { candidates, .. } => exactly(candidates, 1),
        C::DamageRecipient {
            player,
            planeswalkers,
            ..
        } => shown(
            state,
            std::iter::once(Shown::Player(*player))
                .chain(planeswalkers.iter().map(|o| Shown::Object(*o)))
                .collect(),
        ),
        C::ChoosePile { piles, .. } => {
            shown(state, piles.iter().cloned().map(Shown::Pile).collect())
        }
        C::RemoveCounters { options, .. } => labelled(state, options.len()),
        C::CounterKind {
            options, optional, ..
        } => labelled(state, options.len() + usize::from(*optional)),
        C::ChangeText { options, .. } => labelled(state, options.len()),
        C::ChooseDungeon { options, .. } => labelled(state, options.len()),
        C::ChooseRoom { rooms, .. } => labelled(state, rooms.len()),
        C::HybridMana { options, .. } => {
            shown(state, options.iter().copied().map(Shown::Mana).collect())
        }
        C::ChoiceOf { options } => labelled(state, options.len()),
        C::ChooseCost { options, .. } => labelled(state, options.len() + 1),
        C::TopOrBottom { .. }
        | C::MutateOver { .. }
        | C::ApplyReplacement { .. }
        | C::AssignItsDamageYourself { .. }
        | C::Optional { .. } => labelled(state, 2),
        C::Color => labelled(state, Color::ALL.len()),
        C::CardType => labelled(state, CardType::ALL.len()),
        C::FriendOrFoe { .. } => labelled(state, 2),
        C::PermanentType => labelled(state, CardType::PERMANENT_TYPES.len()),
        C::CardTypeAmong { among } => labelled(state, among.len()),
        C::Colors => Asked::Several {
            labels: choice_labels(state),
        },
        C::ChangeCreatureType { not_to, from, .. } => match from {
            None => creature_type(&[]),
            // "With another": not the type being replaced.
            Some(from) => {
                let mut not = not_to.clone();
                not.push(from.clone());
                creature_type(&not)
            }
        },
        C::CreatureType => creature_type(&[]),
        C::CreatureTypeAmong { among, .. } => name(among.iter().map(String::as_str)),
        C::CreatureTypeOtherThan { other_than } => creature_type(other_than),
        C::BasicLandType | C::SecondBasicLandType => name(BASIC_LAND_TYPES),
        C::LandType => name(LAND_TYPES.iter().copied()),
        C::PlaneswalkerType => name(PLANESWALKER_TYPES.iter().copied()),
        C::NonbasicLandType => name(crate::subtypes::nonbasic_land_types()),
        C::CardName { kind } => Asked::CardName { kind: *kind },
        C::Number { min, max, .. } => Asked::Number {
            min: *min,
            max: *max,
            or_zero: false,
            zero_label: None,
        },
        C::NumberAmong { among, .. } => labelled(state, among.len()),
        // Rule 701.38a.
        C::Vote { options, .. } => {
            let players: Vec<Shown> = options
                .iter()
                .filter_map(|o| match o {
                    crate::mechanics::vote::VoteFor::Player(p) => Some(Shown::Player(*p)),
                    _ => None,
                })
                .collect();
            match players.is_empty() {
                true => labelled(state, options.len()),
                false => shown(state, players),
            }
        }
        C::BidLife { high, .. } => Asked::Number {
            min: high + 1,
            max: None,
            or_zero: true,
            zero_label: Some(tr!("decision-label-let-bid-stand")),
        },
        C::ActivateManaAbilities {
            permanents,
            may_stop,
        } => Asked::ManaAbility {
            permanents: permanents.clone(),
            may_stop: *may_stop,
        },
        C::DivideDamage {
            candidates, amount, ..
        } => divided(candidates, *amount),
        C::DistributeCounters {
            candidates, count, ..
        } => divided(candidates, *count),
        C::OrderTimestamps { objects, .. } => order(objects),
        C::OrderCards { cards, .. } | C::ArrangeGraveyard { cards } => order(cards),
        C::LibraryPositions { cards, top, .. } => match top {
            None => any_number(cards).ordered(),
            Some(_) => order(cards),
        },
        C::Proliferate { objects, players } => Asked::AnyOf {
            among: objects
                .iter()
                .map(|o| Target::Object(*o))
                .chain(players.iter().map(|p| Target::Player(*p)))
                .collect(),
        },
        C::PayCost {
            mana,
            waterbend,
            exile_from_graveyard,
            collect_evidence,
            exile,
            sacrifice,
            sacrifice_count,
            discard,
            any_number_of_times,
            wanted,
            ..
        } => {
            use CostChoiceKind as K;
            let graveyard = || -> Vec<ObjectId> {
                let cards = state.player(player).graveyard.iter().copied();
                cards.filter(|c| !exile.contains(c)).collect()
            };
            let mut costs = vec![];
            // Rule 701.67a: its generic mana may be paid by tapping these.
            if *waterbend {
                let words = tr!("decision-pay-part-waterbend", mana = mana.to_string());
                let generic = if mana.x_count() > 0 {
                    0
                } else {
                    mana.generic()
                };
                costs.push(
                    CostChoice::new(K::Waterbend, words)
                        .count(generic as usize)
                        .mana(mana)
                        .optional(true)
                        .candidates(tappable_artifacts_and_creatures(state, player)),
                );
            }
            if !sacrifice.is_empty() {
                let count = *sacrifice_count as usize;
                let what = super::decision_words::to_sacrifice(state, player, wanted, count);
                let words = tr!("decision-pay-part-sacrifice", permanent = what);
                costs.push(
                    CostChoice::new(K::Sacrifice, words)
                        .count(count)
                        .candidates(sacrifice.clone()),
                );
            }
            if *discard > 0 {
                let n = *discard as usize;
                let words = tr!("decision-pay-part-discard", cards = cards(n));
                costs.push(
                    CostChoice::new(K::Discard, words)
                        .count(n)
                        .candidates(state.player(player).hand.clone()),
                );
            }
            if *exile_from_graveyard > 0 {
                let n = *exile_from_graveyard as usize;
                let words = tr!("decision-pay-part-exile-from-graveyard", cards = cards(n));
                costs.push(
                    CostChoice::new(K::Exile, words)
                        .count(n)
                        .candidates(graveyard()),
                );
            }
            // Rule 701.59a.
            if let Some(n) = collect_evidence.filter(|n| *n > 0) {
                let words = tr!("cost-choice-collect-evidence", count = n);
                let candidates = graveyard();
                let mut evidence = CostChoice::new(K::CollectEvidence, words);
                evidence.mana_value = Some(n);
                evidence.values = candidates
                    .iter()
                    .map(|c| crate::mechanics::collect_evidence::mana_value(state, *c) as i32)
                    .collect();
                costs.push(evidence.candidates(candidates));
            }
            Asked::Payment {
                costs: costs.into_iter().map(|c| c.labelled(state)).collect(),
                any_number_of_times: *any_number_of_times,
                most_times: None,
                has_x: mana.x_count() > 0,
            }
        }
    }
}

/// `amount` divided as the player likes among objects.
fn divided(among: &[ObjectId], amount: u32) -> Asked {
    Asked::Division {
        among: among.iter().map(|o| (Target::Object(*o), amount)).collect(),
        amount,
        answer: DivisionAnswer::Objects,
    }
}

fn play(cards: &[ObjectId], lands: &[ObjectId]) -> Asked {
    Asked::Play {
        cards: cards.to_vec(),
        lands: lands.to_vec(),
        may_decline: true,
        transformed: false,
    }
}

/// Cards `player` owns outside the game.
fn outside(player: PlayerId, cards: &[usize]) -> impl Iterator<Item = Shown> + '_ {
    cards.iter().map(move |i| Shown::Outside(player, *i))
}
