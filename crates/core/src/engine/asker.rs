//! Who asks a question about the game: what "you", "this", "it" and "that
//! many" mean in a filter, an amount or a condition.

use crate::effect::{Amount, Objects};
use crate::ids::{ObjectId, PlayerId};
use crate::object::GameObject;
use crate::state::{GameState, ResolutionContext};
use crate::target::{ControllerFilter, Predicate, Target};

/// The targets a target's own description may refer to while targets are
/// being chosen (rule 601.2c: in order, so "target creature they control"
/// is described by the player targeted before it).
#[derive(Clone, Copy)]
pub(crate) enum ChosenTargets<'a> {
    /// None is chosen yet: anything some choice of them allows fits.
    NotYet,
    /// These are, in order.
    These(&'a [Target]),
}

/// What the words of a filter, amount or event pattern refer to: "you" and
/// "this", and for a spell or ability being followed its context (its
/// targets, X, what its instructions did: rule 608.2c).
#[derive(Clone, Copy)]
pub(crate) struct Asker<'a> {
    pub controller: PlayerId,
    pub source: Option<ObjectId>,
    /// Rule 400.7: "this" is the source as it is, not the permanent it was
    /// before (`ResolutionContext::source_as_it_is`).
    pub source_as_it_is: bool,
    /// The object the question is about ("its controller", rules 611.3a,
    /// 608.2h), when there is one.
    pub affected: Option<ObjectId>,
    pub ctx: Option<&'a ResolutionContext>,
    /// Rule 201.5a: the object that granted the ability asking, when its
    /// trigger event is judged (`ctx` has it once it's followed).
    pub granter: Option<ObjectId>,
    /// While targets are being chosen, those chosen so far.
    pub targets: Option<ChosenTargets<'a>>,
    /// Rules 601.3b / 202.3e: a card judged as the spell it's proposed as,
    /// and the X chosen for it.
    pub proposed: Option<(ObjectId, u32)>,
}

impl<'a> Asker<'a> {
    pub(crate) fn new(controller: PlayerId, source: Option<ObjectId>) -> Self {
        Asker {
            controller,
            source,
            source_as_it_is: false,
            affected: None,
            ctx: None,
            granter: None,
            targets: None,
            proposed: None,
        }
    }

    pub(crate) fn of(ctx: &'a ResolutionContext) -> Self {
        Asker {
            controller: ctx.controller,
            source: Some(ctx.source),
            source_as_it_is: ctx.source_as_it_is,
            affected: ctx.affected,
            ctx: Some(ctx),
            granter: ctx.granted_by,
            targets: None,
            proposed: None,
        }
    }

    /// The source as it is or, once it has left the battlefield this turn,
    /// as it last existed there (rules 113.7a, 608.2h).
    pub(crate) fn source_object<'s>(&self, s: &'s GameState) -> Option<&'s GameObject> {
        match self.source_as_it_is {
            true => s.object(self.source?),
            false => s.last_known_object(self.source?),
        }
    }

    /// The same question with `player` as "you" (a player who isn't the
    /// spell's or ability's controller, following its instructions).
    pub(crate) fn as_player(self, player: PlayerId) -> Self {
        Asker {
            controller: player,
            ..self
        }
    }

    /// The same question while targets are being chosen, `targets` so far.
    pub(crate) fn choosing(self, targets: ChosenTargets<'a>) -> Self {
        Asker {
            targets: Some(targets),
            ..self
        }
    }

    /// The same question while `card` is proposed as a spell with this X
    /// (rule 601.3b: an effect that lets a player cast some spells looks at
    /// the choices made for the spell).
    pub(crate) fn proposing(self, card: ObjectId, x: u32) -> Self {
        Asker {
            proposed: Some((card, x)),
            ..self
        }
    }

    /// The same question about the object `id` ("its").
    fn about(self, id: ObjectId) -> Self {
        Asker {
            affected: Some(id),
            ..self
        }
    }

    /// The context of what's being cast or activated, with the targets
    /// chosen so far.
    fn with_targets(self, s: &GameState, targets: &[Target]) -> ResolutionContext {
        let source = self.source.unwrap_or(ObjectId(u32::MAX));
        let mut ctx = ResolutionContext::new(self.controller, source);
        ctx.x = s.object(source).map_or(0, |o| o.x);
        ctx.affected = self.affected;
        ctx.source_as_it_is = self.source_as_it_is;
        ctx.targets = targets.iter().copied().map(Some).collect();
        ctx
    }

    /// Whether `card` has a name in common with target `i` (rule 201.2a);
    /// `None` if the target's not known.
    pub(crate) fn shares_name_with_target(
        self,
        s: &GameState,
        i: usize,
        card: &crate::card::CardDefinition,
    ) -> Option<bool> {
        let target = match self.targets {
            Some(ChosenTargets::NotYet) => return None,
            Some(ChosenTargets::These(targets)) => self.with_targets(s, targets).target_named(s, i),
            None => self.ctx?.target_named(s, i),
        };
        Some(target.is_some_and(|t| card.shares_name_with(&t)))
    }

    /// Called for a reference this asker has nothing for: in a debug build,
    /// a question that lost its context on the way is an error, not a
    /// description that quietly restricts nothing. (While targets are
    /// being chosen, one not chosen yet is expected.)
    pub(super) fn expect_known(self, reference: &dyn std::fmt::Debug) {
        debug_assert!(
            self.targets.is_some() || self.ctx.is_some(),
            "{reference:?} asked with nothing to refer to, by {:?} of player {:?}",
            self.source,
            self.controller,
        );
    }

    /// The value of `a` (rule 608.2h: determined as it's asked).
    pub(crate) fn amount(self, s: &GameState, a: &Amount) -> i32 {
        if let Some(ChosenTargets::These(targets)) = self.targets {
            return crate::engine::resolve::amount(s, &self.with_targets(s, targets), a);
        }
        match self.ctx {
            None => s.evaluate_amount_affecting(a, self.controller, self.source, self.affected),
            Some(ctx) if ctx.affected == self.affected => crate::engine::resolve::amount(s, ctx, a),
            Some(ctx) => {
                let mut ctx = ctx.clone();
                ctx.affected = self.affected;
                ctx.source_as_it_is = self.source_as_it_is;
                crate::engine::resolve::amount(s, &ctx, a)
            }
        }
    }

    /// The bound `a` sets on the object judged, `id` ("with mana value less
    /// than that creature's"): none while it's read from a target not chosen
    /// yet.
    pub(crate) fn bound(self, s: &GameState, a: Option<&Amount>, id: ObjectId) -> Option<i32> {
        let a = a?;
        if matches!(self.targets, Some(ChosenTargets::NotYet))
            && super::targets::refers_to_targets(a)
        {
            return None;
        }
        Some(match self.affected {
            Some(_) => self.amount(s, a),
            None => self.amount_for(s, a, id),
        })
    }

    /// The value of `a` for the object judged, `id`.
    pub(crate) fn amount_for(self, s: &GameState, a: &Amount, id: ObjectId) -> i32 {
        self.about(id).amount(s, a)
    }

    /// The objects `p` names: those listed in it, or those a reference to
    /// what is being followed ("that creature", "the cards milled this
    /// way") stands for. `None` if it names none.
    pub(crate) fn named_objects(self, s: &GameState, p: &Predicate) -> Option<Vec<ObjectId>> {
        match p {
            Predicate::ObjectIn(ids) => Some(ids.clone()),
            Predicate::IsTarget(i) if self.targets.is_some() => match self.targets? {
                ChosenTargets::NotYet => None,
                ChosenTargets::These(targets) => Some(match targets.get(*i) {
                    Some(Target::Object(id)) => vec![*id],
                    _ => vec![],
                }),
            },
            // Rule 603.7c: what the objects a delayed triggered ability
            // follows have become; it lists them itself.
            Predicate::Became(Objects::Matching(f))
                if self.ctx.is_none() && matches!(f.all[..], [Predicate::ObjectIn(_)]) =>
            {
                self.with_targets(s, &[]).named_objects(s, p)
            }
            p => self.ctx?.named_objects(s, p),
        }
    }

    /// Whether `player` is the one `wanted` names, when only what is being
    /// followed or chosen knows it ("target player", "that player").
    pub(crate) fn is_player_named(
        self,
        s: &GameState,
        wanted: ControllerFilter,
        player: PlayerId,
    ) -> bool {
        let named = match (self.targets, wanted) {
            (
                Some(targets),
                ControllerFilter::TargetPlayer(i) | ControllerFilter::TargetPlayerOrController(i),
            ) => match targets {
                ChosenTargets::NotYet => return true,
                ChosenTargets::These(targets) => match targets.get(i) {
                    Some(Target::Player(p)) => Some(*p),
                    // Rules 115.1 / 608.2h: "that player or that
                    // planeswalker's controller", as it last existed once it
                    // has left.
                    Some(Target::Object(id))
                        if matches!(wanted, ControllerFilter::TargetPlayerOrController(_)) =>
                    {
                        s.last_known_object(*id).map(|o| o.controller)
                    }
                    _ => None,
                },
            },
            _ => {
                self.expect_known(&wanted);
                self.ctx.and_then(|ctx| ctx.player_named(s, wanted))
            }
        };
        named == Some(player)
    }
}
