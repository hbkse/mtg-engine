//! Whether the client queries offer an action: what a client that offers
//! only what `mtg_engine::queries` says lets its
//! player do. A stored solution step `apply` accepts but no query offers
//! is a move the player can't make with such a client.
//!
//! Each kind of action is judged by the queries a client builds it from:
//! a cast by `playable_cards` (or the pending cast decision,
//! `pending_cast`) and `cast_info` (the alternative cost and each
//! cost-paying keyword it names), foretelling by `cast_info`'s `foretell`,
//! an activation by `abilities_for` and `can_activate`, playing a land by
//! `playable_lands`, attacks by `attack_options`, special actions by
//! `special_actions`. Answers to a pending decision are offered by it.

use mtg_engine_core::queries::{self, CastInfo, CostChoiceKind};
use mtg_engine_core::{AdditionalCost, AlternativeCost, CardToPlay, GameAction, GameState};

/// `None` when the queries offer `action` in `s`, else why not.
pub fn not_offered(s: &GameState, action: &GameAction) -> Option<String> {
    match action {
        GameAction::CastSpell {
            player,
            card,
            payment,
            back_face,
            permission,
            ..
        } => {
            let CardToPlay::Object(id) = *card else {
                // Outside the game: `playable_cards` lists those too.
                let listed = queries::playable_cards(s, *player)
                    .cards
                    .iter()
                    .any(|c| c.outside.is_some());
                return (!listed).then(|| "playable_cards lists no card outside".into());
            };
            let pending = queries::pending_cast(s);
            let by_effect = pending.as_ref().is_some_and(|p| p.cards.contains(&id));
            if by_effect {
                // The decision names its alternative itself.
                return None;
            }
            let listed = queries::playable_cards(s, *player)
                .cards
                .iter()
                .any(|c| c.object == id && c.kind == queries::PlayKind::Spell);
            if !listed {
                return Some(format!("playable_cards doesn't list {}", id.0));
            }
            let info = match queries::cast_info(s, id, *back_face) {
                Ok(info) => info,
                Err(e) => return Some(format!("cast_info refuses: {e}")),
            };
            let info = match permission {
                None => info,
                Some(p) => match info.permissions.into_iter().find(|i| i.source == *p) {
                    Some(by) => *by.info,
                    None => return Some(format!("cast_info doesn't offer it by {}", p.0)),
                },
            };
            if let Some(alt) = payment.alternative
                && !alternative_offered(&info, alt)
            {
                return Some(format!("cast_info doesn't offer {alt:?}"));
            }
            for a in &payment.additional {
                if let Some(kind) = paying_keyword(a)
                    && !info.costs.iter().any(|c| c.kind == kind)
                {
                    return Some(format!("cast_info doesn't offer {kind:?}"));
                }
            }
            None
        }
        GameAction::Foretell { card, .. } => {
            let info = queries::cast_info(s, *card, false).ok()?;
            match (&info.foretell, &info.labels.foretell) {
                (Some(_), Some(_)) => None,
                _ => Some(format!("cast_info doesn't offer foretelling {}", card.0)),
            }
        }
        GameAction::ActivateAbility {
            player,
            source,
            ability,
            ..
        } => {
            let listed = queries::abilities_for(s, *source, *player, None)
                .iter()
                .any(|a| a.index == *ability);
            if !listed {
                return Some(format!(
                    "abilities_for doesn't list {}'s {ability}",
                    source.0
                ));
            }
            (!queries::can_activate(s, *player, *source, *ability))
                .then(|| format!("can_activate says no to {}'s {ability}", source.0))
        }
        GameAction::PlayLand {
            player,
            card,
            permission,
            ..
        } => {
            let listed = queries::playable_lands(s, *player).cards.iter().any(|c| {
                let named = permission.is_none_or(|p| {
                    let mut by = c.permissions.iter().flat_map(|by| &by.options);
                    by.any(|o| o.source == p)
                });
                named
                    && match card {
                        CardToPlay::Object(id) => c.object == *id && c.outside.is_none(),
                        CardToPlay::Outside { outside } => c.outside == Some(*outside),
                    }
            });
            (!listed).then(|| "playable_lands doesn't list it".into())
        }
        GameAction::DeclareAttackers {
            player,
            attackers,
            bands,
            ..
        } => {
            let options = queries::attack_options(s, *player);
            attackers
                .iter()
                .find_map(|d| {
                    let ok = options
                        .iter()
                        .any(|o| o.attacker == d.attacker && o.targets.contains(&d.target));
                    (!ok).then(|| format!("attack_options doesn't offer {}", d.attacker.0))
                })
                .or_else(|| {
                    let unbanded =
                        GameAction::declare_attackers(*player, attackers.clone()).build();
                    bands.iter().find_map(|band| {
                        let ok =
                            queries::band_options(s, &unbanded, band).is_some_and(|o| o.complete);
                        (!ok).then(|| format!("band_options doesn't offer {band:?}"))
                    })
                })
        }
        GameAction::TakeSpecialAction { player, index, .. } => {
            let listed = queries::special_actions(s, *player)
                .iter()
                .any(|a| a.index == *index);
            (!listed).then(|| format!("special_actions doesn't list {index}"))
        }
        // Answers to the pending decision, passing, and the rest: offered
        // whenever `apply` takes them (the decision asks for them).
        _ => None,
    }
}

/// Whether `info` offers casting for `alt` (rule 118.9).
fn alternative_offered(info: &CastInfo, alt: AlternativeCost) -> bool {
    match alt {
        AlternativeCost::Flashback => {
            info.flashback.is_some() || info.keyword_costs.iter().any(|k| k.alternative == alt)
        }
        AlternativeCost::Printed => {
            info.alternative.is_some() || info.keyword_costs.iter().any(|k| k.alternative == alt)
        }
        _ => info.keyword_costs.iter().any(|k| k.alternative == alt),
    }
}

/// The cost choice a cost-paying keyword's part of a payment answers
/// (convoke 702.51a, improvise 702.126a, delve 702.66a).
fn paying_keyword(a: &AdditionalCost) -> Option<CostChoiceKind> {
    match a {
        AdditionalCost::Convoke(ids) if !ids.is_empty() => Some(CostChoiceKind::Convoke),
        AdditionalCost::Improvise(ids) if !ids.is_empty() => Some(CostChoiceKind::Improvise),
        AdditionalCost::Delve(ids) if !ids.is_empty() => Some(CostChoiceKind::Delve),
        _ => None,
    }
}
