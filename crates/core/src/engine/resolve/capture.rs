//! What outlives the spell or ability that made it (a delayed trigger, a
//! continuous effect, a permission, an ability given to a player) keeps
//! what its words meant then: rules 603.7c, 608.2h, 611.2c. `capture` fixes
//! every reference to the resolution in it, in one place, by a walk over
//! all it says (`walk`).
//!
//! What is left as written is judged when it's asked: "you", "this", the
//! rest of each description (611.2c: an effect that changes no
//! characteristics covers objects that arrive later), and whether a
//! condition holds. An activated or triggered ability it quotes, and the
//! effects in it, have references of their own (targets, "that many"), so
//! those are left alone too, apart from the names that only this resolution
//! gives ("that creature gains '..., copy the exiled card'").

use super::effects::{chosen_color, chosen_type};
use super::{amount, object_ids, players};
use crate::ability::{Ability, ActivatedAbility, Restriction, TriggeredAbility, Who};
use crate::effect::{Amount, Condition, Effect, Objects, PlayerRef, That};
use crate::engine::resolve::ThisWay;
use crate::event::Window;
use crate::ids::PlayerId;
use crate::mana::Color;
use crate::name::Name;
use crate::state::{GameState, ResolutionContext};
use crate::target::{
    ControllerFilter, FilterZone, ObjectFilter, Predicate, SourceRelation, TargetSpec,
};
use crate::walk::{Visitor, Walk};
use std::collections::BTreeSet;

/// No player: what a reference to a player stands for when there is none.
const NOBODY: PlayerId = PlayerId(u8::MAX);

impl ResolutionContext {
    /// Rules 201.5a / 601.2a: `ability`, which this resolution grants, with
    /// "the player who cast [this spell]" fixed: no one for a copy that
    /// wasn't cast.
    pub(crate) fn bind_caster(&self, s: &GameState, ability: &mut Ability) {
        let caster = s.object(self.source).and_then(|o| o.cast_by);
        crate::walk::each_player(ability, &mut |p| {
            if *p == PlayerRef::CasterOfGranter {
                *p = PlayerRef::Specific(caster.unwrap_or(NOBODY));
            }
        });
    }

    /// `it` with everything it says about this resolution fixed: the
    /// targets, "that player", what its instructions did, what it chose,
    /// X, and each amount in a description (rule 608.2h: determined once).
    pub(crate) fn capture<T: Walk + Clone>(&self, s: &GameState, it: &T) -> T {
        let mut it = it.clone();
        it.walk(&mut Capture {
            s,
            ctx: self,
            live: false,
            own_targets: false,
        });
        it
    }

    /// `capture` for what is judged again as time passes (an ability an
    /// object gains, the targets of a reflexive trigger): an amount read
    /// from the game stays an amount, and only the numbers this resolution
    /// alone knows in it are fixed.
    pub(crate) fn capture_live<T: Walk + Clone>(&self, s: &GameState, it: &T) -> T {
        let mut it = it.clone();
        it.walk(&mut Capture {
            s,
            ctx: self,
            live: true,
            own_targets: false,
        });
        it
    }
}

struct Capture<'a> {
    s: &'a GameState,
    ctx: &'a ResolutionContext,
    /// Whether amounts are read from the game again each time.
    live: bool,
    /// Whether target numbers are those of the ability being described (a
    /// reflexive trigger's), not this resolution's.
    own_targets: bool,
}

impl Capture<'_> {
    fn one_player(&self, p: PlayerRef) -> PlayerId {
        match players(self.s, self.ctx, p).as_slice() {
            [p] => *p,
            _ => NOBODY,
        }
    }

    /// The color, type or name chosen as this resolved, or by its source
    /// (rules 607.2d, 608.2d, 614.12a). With none chosen the description
    /// matches nothing (607.5a).
    fn chosen(&self, which: SourceRelation) -> Option<Predicate> {
        let source = self.s.last_known_object(self.ctx.source);
        let color = |c: Option<Color>| Predicate::Color(c.into_iter().collect());
        Some(match which {
            SourceRelation::ChosenColor => color(chosen_color(self.s, self.ctx)),
            SourceRelation::SecondChosenColor => color(source.and_then(|o| o.second_chosen_color)),
            SourceRelation::ColorOfEventMana => Predicate::Color(
                self.ctx
                    .event_mana
                    .iter()
                    .filter_map(|m| m.color())
                    .collect(),
            ),
            SourceRelation::ChosenType => {
                Predicate::Subtype(chosen_type(self.s, self.ctx).into_iter().collect())
            }
            SourceRelation::TypeChosenThisWay => Predicate::Subtype(self.ctx.types_chosen.clone()),
            SourceRelation::ChosenCardType => Predicate::Type(
                source
                    .and_then(|o| o.chosen_card_type)
                    .into_iter()
                    .collect(),
            ),
            SourceRelation::ChosenName => self
                .ctx
                .name_chosen()
                .cloned()
                .map(Predicate::Name)
                .or_else(|| source.and_then(crate::engine::targets::chosen_names))
                .unwrap_or(Predicate::ObjectIn(vec![])),
            SourceRelation::AnyNameChosen => source
                .and_then(crate::engine::targets::any_name_chosen)
                .unwrap_or(Predicate::ObjectIn(vec![])),
            _ => return None,
        })
    }
}

impl Capture<'_> {
    /// Whether `o` means what this resolution targets, moved, chose or was paid
    /// with.
    fn names_this_resolution(&self, o: &Objects) -> bool {
        match o {
            Objects::Target(_)
            | Objects::EachTarget
            | Objects::TargetsOfInstance(_)
            | Objects::TargetsOf(_)
            | Objects::TargetAsChosen(_) => !self.own_targets,
            Objects::Called(_)
            | Objects::LastMoved
            | Objects::MostVoted
            | Objects::VotedFor
            | Objects::LastSacrificed
            | Objects::PaidForCost
            | Objects::PermanentsPaidForCost
            | Objects::ConvokedThis
            | Objects::LastChosen
            | Objects::Tracked
            | Objects::LastTapped
            | Objects::CastThisWay
            | Objects::CounteredAbilitySources
            | Objects::CopiedBy(_)
            | Objects::Triggering
            | Objects::TriggeringOther => true,
            Objects::This
            | Objects::Attached
            | Objects::Matching(_)
            | Objects::InEvents { .. }
            | Objects::OnStack { .. }
            | Objects::ExiledWithThis
            | Objects::LinkedToThis
            | Objects::TopOfLibrary { .. }
            | Objects::BottomOfLibrary { .. }
            | Objects::DamageSource
            | Objects::Affected
            | Objects::ReturnedForCost
            | Objects::DiscardedForCost
            | Objects::SacrificedForCost
            | Objects::ChosenForCost
            | Objects::ExiledForCost => false,
        }
    }
}

/// What fixes the names an ability quoted by the resolution reads and
/// doesn't give itself: rules 607.1 / 608.2h: "the exiled card" in it is the
/// one this resolution exiled, however often the ability is used later.
struct OuterNames<'a> {
    s: &'a GameState,
    ctx: &'a ResolutionContext,
    names: BTreeSet<Name>,
}

impl OuterNames<'_> {
    fn has(&self, that: That) -> bool {
        matches!(that, That::Called(name) if self.names.contains(&name))
    }
}

impl Visitor for OuterNames<'_> {
    fn objects(&mut self, o: &mut Objects) -> bool {
        if let Objects::Called(name) = o
            && self.names.contains(name)
        {
            let ids = object_ids(self.s, self.ctx, o);
            *o = Objects::Matching(
                ObjectFilter::in_zone(FilterZone::Any).with(Predicate::ObjectIn(ids)),
            );
            return false;
        }
        true
    }

    fn amount(&mut self, a: &mut Amount) -> bool {
        if let Amount::Called(name) | Amount::ExcessNamed(name) = a
            && self.names.contains(name)
        {
            *a = Amount::Fixed(amount(self.s, self.ctx, a));
            return false;
        }
        true
    }

    fn player(&mut self, p: &mut PlayerRef) -> bool {
        if let PlayerRef::ControllerOf(that) | PlayerRef::OwnerOf(that) = *p
            && self.has(that)
        {
            let who = players(self.s, self.ctx, *p).first().copied();
            *p = PlayerRef::Specific(who.unwrap_or(NOBODY));
        }
        true
    }

    fn whose(&mut self, c: &mut ControllerFilter) -> bool {
        if let ControllerFilter::ControllerOf(that) = *c
            && self.has(that)
        {
            let who = self.ctx.player_named(self.s, *c);
            *c = ControllerFilter::Specific(who.unwrap_or(NOBODY));
        }
        true
    }
}

impl Capture<'_> {
    /// An ability it quotes: its own references stay as they are.
    fn quoted<T: Walk + Clone>(&self, ability: &mut T) {
        let mut names = crate::name::given_outside(ability);
        names.retain(|name| self.ctx.known(*name).is_some());
        if !names.is_empty() {
            ability.walk(&mut OuterNames {
                s: self.s,
                ctx: self.ctx,
                names,
            });
        }
    }
}

impl Visitor for Capture<'_> {
    fn activated(&mut self, a: &mut ActivatedAbility) -> bool {
        self.quoted(a);
        false
    }
    fn triggered(&mut self, a: &mut TriggeredAbility) -> bool {
        self.quoted(a);
        false
    }
    fn effect(&mut self, _: &mut Effect) -> bool {
        false
    }

    /// Rules 603.12 / 601.2c: its targets are its own, chosen and checked
    /// (608.2b) as the game is then.
    fn target_spec(&mut self, spec: &mut TargetSpec) -> bool {
        if !self.own_targets {
            spec.walk(&mut Capture {
                live: true,
                own_targets: true,
                ..*self
            });
        }
        self.own_targets
    }

    /// Whether it holds is asked again each time.
    fn condition(&mut self, c: &mut Condition) -> bool {
        if !self.live {
            c.walk(&mut Capture {
                live: true,
                ..*self
            });
            return false;
        }
        true
    }

    fn predicate(&mut self, p: &mut Predicate) -> bool {
        let named = match p {
            Predicate::EventsThisTurn {
                window: Window::ThisResolution,
                ..
            } => Some(match self.ctx.done_this_way(self.s, p) {
                ThisWay::To(ids) => Predicate::ObjectIn(ids),
                ThisWay::NotTo(ids) => Predicate::Not(Box::new(Predicate::ObjectIn(ids))),
            }),
            // Rule 603.7c: what the objects become later still counts, so only
            // the objects are fixed.
            Predicate::Became(_) => None,
            Predicate::Is(what) | Predicate::TargetedBy(what)
                if !self.names_this_resolution(what) =>
            {
                None
            }
            Predicate::SameNameAs(what) if self.names_this_resolution(what) => {
                Some(self.ctx.same_name_as(self.s, what))
            }
            Predicate::IsTarget(_)
            | Predicate::SameNameAsTarget(_)
            | Predicate::SameNameAsSplicedOnto(_)
            | Predicate::AttachableBy(_)
            | Predicate::AmongTargets
                if self.own_targets =>
            {
                None
            }
            Predicate::SameNameAsTarget(i) => {
                Some(self.ctx.same_name_as(self.s, &Objects::Target(*i)))
            }
            Predicate::SameNameAsSplicedOnto(i) => Some(Predicate::AnyOf(
                self.ctx
                    .names_spliced_onto_target(self.s, *i)
                    .into_iter()
                    .map(|name| ObjectFilter::in_zone(FilterZone::Any).with(Predicate::Name(name)))
                    .collect(),
            )),
            Predicate::Source(relation) => self
                .chosen(*relation)
                .or_else(|| self.ctx.named_objects(self.s, p).map(Predicate::ObjectIn)),
            // Rule 608.2h: an amount about the object judged is computed as
            // it's judged; only what this resolution alone knows in it is
            // fixed.
            Predicate::AmountForItAtLeast { amount, .. } => {
                amount.walk(&mut Capture {
                    live: true,
                    ..*self
                });
                return false;
            }
            _ => self.ctx.named_objects(self.s, p).map(Predicate::ObjectIn),
        };
        match named {
            Some(named) => {
                *p = named;
                false
            }
            None => true,
        }
    }

    fn amount(&mut self, a: &mut Amount) -> bool {
        let known_only_here = match a {
            Amount::Fixed(_) => return false,
            Amount::X
            | Amount::LastCount
            | Amount::Called(_)
            | Amount::ExcessNamed(_)
            | Amount::EventAmount
            | Amount::LastExcessDamage
            | Amount::EventExcessDamage
            | Amount::EventManaSpent(_)
            | Amount::PreventedThisWay
            | Amount::LifePaidToActivate
            | Amount::ManaSpentToActivate(_) => true,
            Amount::Quantity { of, .. } | Amount::Aggregate { over: of, .. } => {
                self.names_this_resolution(of)
            }
            _ => false,
        };
        if known_only_here || !self.live {
            *a = Amount::Fixed(amount(self.s, self.ctx, a));
            return false;
        }
        true
    }

    fn objects(&mut self, o: &mut Objects) -> bool {
        if self.names_this_resolution(o) {
            let ids = object_ids(self.s, self.ctx, o);
            *o = Objects::Matching(
                ObjectFilter::in_zone(FilterZone::Any).with(Predicate::ObjectIn(ids)),
            );
            return false;
        }
        true
    }

    fn player(&mut self, p: &mut PlayerRef) -> bool {
        if (!self.own_targets
            && matches!(
                p,
                PlayerRef::Target(_)
                    | PlayerRef::ControllerOfTarget(_)
                    | PlayerRef::OwnerOfTarget(_)
                    | PlayerRef::TargetOrItsController(_)
            ))
            || (matches!(
                p,
                PlayerRef::Triggering | PlayerRef::ControllerOf(_) | PlayerRef::OwnerOf(_)
            ) && !players(self.s, self.ctx, *p).is_empty())
            || (*p == PlayerRef::ThatPlayer && self.ctx.that_player.is_some())
            // Rule 603.7c: the source may be long gone when it's asked.
            || (*p == PlayerRef::OwnerOfThis
                && !self.live
                && self.s.last_known_object(self.ctx.source).is_some())
        {
            *p = PlayerRef::Specific(self.one_player(*p));
        }
        false
    }

    fn whose(&mut self, c: &mut ControllerFilter) -> bool {
        let player = match c {
            ControllerFilter::TargetPlayer(_) | ControllerFilter::TargetPlayerOrController(_)
                if self.own_targets =>
            {
                None
            }
            ControllerFilter::ThatPlayer if self.own_targets => self.ctx.that_player,
            ControllerFilter::TargetPlayer(_)
            | ControllerFilter::TargetPlayerOrController(_)
            | ControllerFilter::ThatPlayer => {
                Some(self.ctx.player_named(self.s, *c).unwrap_or(NOBODY))
            }
            // Of the event that triggered this ability, if one did; the
            // event a delayed trigger waits for has its own.
            ControllerFilter::TriggeringPlayer | ControllerFilter::ControllerOf(_) => {
                self.ctx.player_named(self.s, *c)
            }
            // "Its controller": of the object the amount is about.
            ControllerFilter::ItsController => self.ctx.affected.map(|id| {
                self.s
                    .last_known_object(id)
                    .map_or(NOBODY, |o| o.controller)
            }),
            _ => None,
        };
        if let Some(player) = player {
            *c = ControllerFilter::Specific(player);
        }
        false
    }

    /// Rule 508.1d: "attacks this turn if able" asks for an attack from here
    /// on.
    fn restriction(&mut self, r: &mut Restriction) -> bool {
        if let Restriction::AttacksThisTurnIfAble { since, .. } = r {
            since.get_or_insert(self.s.history.this_turn.len() as u32);
        }
        true
    }

    fn who(&mut self, w: &mut Who) -> bool {
        if let Who::TargetPlayer(i) = *w {
            *w = Who::Player(self.ctx.player_target(i).unwrap_or(NOBODY));
        }
        false
    }
}
