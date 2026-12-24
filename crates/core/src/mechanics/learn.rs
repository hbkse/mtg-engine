//! Learn (keyword action 701.48): "You may discard a card. If you do, draw
//! a card. If you didn't discard a card, you may reveal a Lesson card you
//! own from outside the game and put it into your hand" (701.48a; Lesson,
//! 205.3k; outside the game, 400.11b).
//!
//! Cards write `Effect::learn()` (`Effect::Learn`). Learning is a
//! replaceable event ("if you would learn", 614.1a,
//! `ProposedEvent::Learn`); unreplaced it is one `Effect::PayOrElse`:
//! the optional discard, then the draw, otherwise the Lesson from outside
//! the game (`Effect::FromOutsideGame`, which lets the player take none).

use crate::ability::{Instead, ProposedEvent, StaticAbility};
use crate::effect::{Effect, PlayerRef, ResolutionCost};
use crate::engine::replacement::{self, Applicable, EffectId};
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::state::{GameState, ResolutionContext};
use crate::target::{FilterZone, ObjectFilter, Target};

impl Effect {
    /// "Learn" (rule 701.48a): the player the effect speaks for (the
    /// ability's controller) learns.
    pub fn learn() -> Effect {
        Effect::Learn
    }
}

impl StaticAbility {
    /// "If you would learn, [you may] instead [effect]" (rules 701.48a,
    /// 614.1a): `optional` for "you may instead". Under
    /// `Condition::this_card_in_your_graveyard()` (`Ability::as_long_as`)
    /// it works from the graveyard (113.6b).
    pub fn instead_of_learning(effect: Effect, optional: bool) -> StaticAbility {
        let instead = Instead::Effect(Box::new(effect));
        StaticAbility::Replace {
            event: ProposedEvent::Learn {
                who: crate::ability::Who::You,
            },
            instead: if optional {
                Instead::Optional(Box::new(instead))
            } else {
                instead
            },
        }
    }
}

/// Rule 701.48a: learning, unreplaced: "you may discard a card. If you do,
/// draw a card. If you didn't discard a card, you may reveal a Lesson card
/// you own from outside the game and put it into your hand."
fn steps() -> Effect {
    Effect::PayOrElse {
        payer: PlayerRef::Controller,
        cost: ResolutionCost::Discard { count: 1 },
        then: Some(Box::new(Effect::draw(1))),
        otherwise: Some(Box::new(Effect::from_outside_game_to_hand(
            ObjectFilter::in_zone(FilterZone::Any).subtype("Lesson"),
        ))),
    }
}

/// One replacement of learning: its id, the effect instead, whether it's
/// optional ("you may instead"), and its controller and source.
type Found = (EffectId, Effect, bool, PlayerId, ObjectId);

/// Rules 701.48a / 614.1a / 616.1: the effect that `ctx.controller`
/// learning becomes: the learning itself, or a replacement's effect instead
/// (rules 614.5: those in `ctx.applied_replacements` were declined and
/// don't apply again). An optional replacement ("you may instead") is the
/// choice between its effect and learning without it.
pub(crate) fn learn(s: &mut GameState, ctx: &ResolutionContext) -> Effect {
    let learner = ctx.controller;
    let applied = ctx.applied_replacements.clone();
    let mut replaced: Option<Found> = None;
    replacement::apply_all(
        s,
        &mut replaced,
        learner,
        Target::Player(learner),
        |s, _| msg!("replacement-event-learn", player = s.player_arg(learner)),
        |s, replaced| {
            if replaced.is_some() {
                return vec![];
            }
            replacement::static_effects(s, None)
                .into_iter()
                .filter(|(src, index, _)| !applied.contains(&EffectId::Static(src.id, *index)))
                .filter_map(|(src, index, st)| {
                    let StaticAbility::Replace {
                        event: ProposedEvent::Learn { who },
                        instead,
                    } = st
                    else {
                        return None;
                    };
                    if !GameState::who_ok(who, learner, src.controller) {
                        return None;
                    }
                    let (effect, optional) = match instead {
                        Instead::Effect(effect) => (*effect, false),
                        Instead::Optional(inner) => match *inner {
                            Instead::Effect(effect) => (*effect, true),
                            _ => return None,
                        },
                        _ => return None,
                    };
                    let id = EffectId::Static(src.id, index);
                    Some(
                        Applicable::of_static(
                            src,
                            index,
                            (id, effect, optional, src.controller, src.id),
                        )
                        .with_side_effects(true),
                    )
                })
                .collect()
        },
        |_, replaced, found| *replaced = Some(found),
    );
    let Some((id, effect, optional, controller, source)) = replaced else {
        s.log(msg!("log-learns", player = s.player_arg(learner)));
        return steps();
    };
    // Rule 614.1a: the effect happens instead, for the replacement's
    // controller with its source as "this".
    let mut rctx = ResolutionContext::new(controller, source);
    rctx.that_player = Some(learner);
    let instead = Effect::InContext {
        ctx: Box::new(rctx),
        effect: Box::new(effect),
    };
    if !optional {
        return instead;
    }
    // "You may instead": or learn, without this replacement (614.5).
    let mut declined = ctx.clone();
    declined.applied_replacements.push(id);
    Effect::ChosenBy {
        chooser: PlayerRef::Specific(controller),
        effect: Box::new(Effect::ChoiceOf(vec![
            instead,
            Effect::InContext {
                ctx: Box::new(declined),
                effect: Box::new(Effect::Learn),
            },
        ])),
    }
}
