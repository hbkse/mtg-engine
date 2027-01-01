//! Discarding cards (rule 701.9).

use super::{move_object, move_to_battlefield};
use crate::ability::{CausedAction, Instead, ProposedEvent, StaticAbility};
use crate::engine::asker::Asker;
use crate::engine::replacement::{Applicable, EffectId};
use crate::engine::{replacement, triggers};
use crate::event::GameEvent;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::state::GameState;
use crate::target::Target;
use crate::zone::Zone;

/// Rule 701.9a: discards a card from `player`'s hand to their graveyard.
/// `cause` is the controller of the spell or ability making the player
/// discard, for "if an opponent causes you to discard this card, put it
/// onto the battlefield instead" (614.1a).
/// Rule 701.9a: discards a card; returns the object it became.
pub(crate) fn discard(
    s: &mut GameState,
    player: PlayerId,
    id: ObjectId,
    cause: Option<PlayerId>,
) -> Option<ObjectId> {
    // Rule 101.2: "your opponents can't cause you to discard cards".
    if cause
        .or(s.resolving_controller())
        .is_some_and(|c| s.cant_cause(player, c, CausedAction::Discard, None))
    {
        return None;
    }
    s.log(msg!(
        "log-discards",
        player = s.player_arg(player),
        card = s.name_arg(id)
    ));
    let new = match discarded_instead(s, player, id, cause) {
        None => move_object(s, id, Zone::Graveyard(player)),
        // Madness (702.35a): discarded, into exile.
        Some(DiscardedInstead::Madness(ability)) => {
            crate::mechanics::madness::discard_into_exile(s, id, ability)
        }
        Some(DiscardedInstead::Static(controller, source, instead)) => match *instead {
            Instead::Effect(effect) => {
                s.log(msg!("log-discard-replaced", card = s.name_arg(id)));
                let mut ctx = crate::state::ResolutionContext::new(controller, source);
                ctx.roles = crate::state::Roles::about(Target::Object(id));
                let ctx = crate::engine::resolve::execute_replacement(s, &effect, &ctx);
                // Rule 701.9a: the card is still discarded; the event
                // names what it became.
                ctx.last_moved.first().copied()
            }
            _ => {
                s.log(msg!("log-onto-battlefield-instead", card = s.name_arg(id)));
                move_to_battlefield(s, id, player, false)
            }
        },
    };
    if let Some(card) = new {
        let cause = cause.or(s.resolving_controller());
        triggers::fire(
            s,
            GameEvent::Discarded {
                player,
                card,
                cause,
            },
        );
    }
    new
}

/// What happens to a discarded card instead of its being put into a graveyard.
#[derive(Clone, PartialEq)]
enum DiscardedInstead {
    /// "Put it onto the battlefield instead", or another effect instead
    /// ("... with two +1/+1 counters on it"), followed for the replacement's
    /// controller with its source as "this" and the discarded card as
    /// `Objects::Triggering`.
    Static(PlayerId, ObjectId, Box<Instead>),
    /// Rule 702.35a: the madness ability at this position among the card's
    /// exiles it.
    Madness(usize),
}

/// Rules 614.1a / 702.35a: what happens instead of `id`, a card `player`
/// discards, being put into their graveyard; with several such effects, the
/// one the player chooses (616.1).
fn discarded_instead(
    s: &mut GameState,
    player: PlayerId,
    id: ObjectId,
    cause: Option<PlayerId>,
) -> Option<DiscardedInstead> {
    let mut chosen = None;
    replacement::apply_all(
        s,
        &mut chosen,
        player,
        Target::Object(id),
        |s, _| msg!("replacement-event-discarded", card = s.name_arg(id)),
        |s, chosen| {
            // Rule 616.1f: it's no longer put into a graveyard.
            if chosen.is_some() {
                return vec![];
            }
            let statics = replacement::static_replacements(s, Some(id), |e| {
                matches!(e, ProposedEvent::Discarded { .. })
            })
            .into_iter()
            .filter_map(|(src, index, st)| match st {
                StaticAbility::Replace {
                    event: ProposedEvent::Discarded { what, by_opponent },
                    instead: instead @ (Instead::PutOntoBattlefield | Instead::Effect(_)),
                } if (!by_opponent || cause.is_some_and(|c| c != player))
                    && crate::engine::targets::matches_ignoring_zone(
                        s,
                        &what,
                        id,
                        Asker::new(src.controller, Some(src.id)),
                    ) =>
                {
                    let instead =
                        DiscardedInstead::Static(src.controller, src.id, Box::new(instead));
                    Some(Applicable::of_static(src, index, instead))
                }
                _ => None,
            });
            let timestamp = s.object(id).map_or(0, |o| o.timestamp);
            let madness = crate::mechanics::madness::abilities(s, player, id)
                .into_iter()
                .map(|(index, costs)| {
                    Applicable::new(
                        EffectId::Static(id, index),
                        timestamp,
                        msg!("replacement-label-madness", cost = costs),
                        DiscardedInstead::Madness(index),
                    )
                });
            statics.chain(madness).collect()
        },
        |_, chosen, instead| *chosen = Some(instead),
    );
    chosen
}

/// Rule 701.9: `player` discards `id`, which an effect lets them put on top
/// of their library instead of into their graveyard (701.9c: unrevealed).
pub(crate) fn discard_to_library_top(
    s: &mut GameState,
    player: PlayerId,
    id: ObjectId,
) -> Option<ObjectId> {
    s.log(msg!(
        "log-discards-onto-library",
        player = s.player_arg(player)
    ));
    let new = move_object(s, id, Zone::Library(player));
    if let Some(card) = new {
        let cause = s.resolving_controller();
        triggers::fire(
            s,
            GameEvent::Discarded {
                player,
                card,
                cause,
            },
        );
    }
    new
}
