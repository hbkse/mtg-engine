//! Warp (rule 702.185): "Warp [cost]" means "You may cast this card from
//! your hand by paying [cost] rather than its mana cost" and "If this
//! spell's warp cost was paid, exile the permanent this spell becomes at the
//! beginning of the next end step. Its owner may cast this card after the
//! current turn has ended for as long as it remains exiled."
//!
//! - The keyword is `Ability::Warp` (its cost may have an X and parts that
//!   aren't mana, "Warp—{B}, Pay 2 life"); a static ability may grant it to
//!   cards in a hand (layer 6, 613.1f), so the card's current abilities
//!   count.
//! - Casting for the warp cost: `AlternativeCost::Warp`, from the hand
//!   (extension point `mechanics::cast_permission`, [`cast_permission`]) or,
//!   with "you may cast this card from your graveyard using its warp
//!   ability" (`Ability::CastFromGraveyardUsing`), from the graveyard; the
//!   warp cost replaces the mana cost (118.9a, extension point
//!   `mechanics::alternative_cost`, [`cost`]). The spell and the permanent
//!   it becomes remember it (`GameObject::alternative_cost_paid`), and so
//!   does the cast event (702.185c: "a spell was warped this turn",
//!   `EventPredicate::AlternativeCostPaid`).
//! - Rule 608.3g: the delayed triggered ability is created as the permanent
//!   is put onto the battlefield (extension point
//!   `mechanics::entered_from_stack`, [`entered_from_stack`]); it exiles the
//!   permanent (`Effect::WarpExile`, [`exile`]), and the card is then a
//!   warped card in exile (702.185b, `GameObject::warped_turn`,
//!   `Predicate::Warped`) its owner may cast after that turn.
//! - The void ability word (207.2c) asks "if a nonland permanent left the
//!   battlefield this turn or a spell was warped this turn"
//!   ([`Condition::void`]).

use crate::ability::{Ability, Cost};
use crate::action::{AlternativeCost, Payment};
use crate::card::CardDefinition;
use crate::effect::{Condition, Effect, Objects};
use crate::engine::zones;
use crate::error::InvalidAction;
use crate::event::{EventFilter, EventKind, EventPredicate, Window};
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::ManaCost;
use crate::mechanics::CastPermission;
use crate::object::GameObject;
use crate::state::{DelayedAt, DelayedTrigger, GameState};
use crate::target::{ObjectFilter, Target};
use crate::zone::Zone;

impl Ability {
    /// Warp [cost] (rule 702.185a).
    pub fn warp(cost: &str) -> Ability {
        Ability::warp_with(cost, vec![])
    }

    /// "Warp—[mana], [other costs]" (rule 702.185a): a warp cost with parts
    /// that aren't mana, paid with it.
    pub fn warp_with(cost: &str, additional: Vec<Cost>) -> Ability {
        Ability::Warp {
            cost: ManaCost::parse(cost).expect("bad warp cost"),
            additional,
        }
    }

    /// "You may cast this card from your graveyard using its warp ability"
    /// (rules 601.3, 702.185a).
    pub fn warp_from_graveyard() -> Ability {
        Ability::CastFromGraveyardUsing(AlternativeCost::Warp)
    }
}

impl Condition {
    /// Void (an ability word, rule 207.2c): "if a nonland permanent left
    /// the battlefield this turn or a spell was warped this turn" (702.185c:
    /// a spell was cast for its warp cost).
    pub fn void() -> Condition {
        Condition::Any(vec![
            Condition::Happened {
                event: EventFilter::leaves_battlefield(
                    ObjectFilter::permanent().not_type(crate::card::CardType::Land),
                ),
                window: Window::ThisTurn,
            },
            Condition::Happened {
                event: EventFilter::new(EventKind::SpellCast)
                    .with(EventPredicate::AlternativeCostPaid(AlternativeCost::Warp)),
                window: Window::ThisTurn,
            },
        ])
    }
}

/// Rule 702.185a: a warp cost may be paid for a card cast from its owner's
/// hand, or from their graveyard if an ability of the card lets it be cast
/// from there using its warp ability; and a warped card in exile (702.185b)
/// may be cast by its owner after the turn it was exiled.
pub(crate) fn cast_permission(
    s: &GameState,
    player: PlayerId,
    card: &GameObject,
    payment: &Payment,
) -> Result<Option<CastPermission>, InvalidAction> {
    if payment.alternative != Some(AlternativeCost::Warp) {
        let warped = card.zone == Zone::Exile
            && card.owner == player
            && card.warped_turn.is_some_and(|t| t < s.turn.number);
        return Ok(warped.then_some(CastPermission::new(false)));
    }
    let allowed = match card.zone {
        Zone::Hand(p) => p == player,
        Zone::Graveyard(_) => {
            s.in_graveyard_to_play_from(player, card.zone)
                && s.ability_list(card.id)
                    .iter()
                    .any(|a| matches!(a, Ability::CastFromGraveyardUsing(AlternativeCost::Warp)))
        }
        _ => false,
    };
    if !allowed {
        return Err(InvalidAction::WrongZone { object: card.id });
    }
    Ok(Some(CastPermission::new(false)))
}

/// Rule 702.185a: the warp cost (and its parts that aren't mana) replaces
/// the mana cost (118.9a); warp may have been granted (613.1f), so
/// `abilities` are the card's current abilities.
pub(crate) fn cost(
    abilities: &[Ability],
    def: &CardDefinition,
) -> Result<(ManaCost, Vec<Cost>), InvalidAction> {
    abilities
        .iter()
        .find_map(|a| match a {
            Ability::Warp { cost, additional } => Some((cost.clone(), additional.clone())),
            _ => None,
        })
        .ok_or_else(|| InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-no-warp", card = crate::i18n::Arg::name(&def.name)),
        })
}

/// Rule 608.3g: as the permanent a spell cast for its warp cost became is
/// put onto the battlefield, warp's delayed triggered ability is created:
/// "exile the permanent this spell becomes at the beginning of the next
/// end step" (702.185a). Its source and controller are the permanent's
/// (603.7g).
pub(crate) fn entered_from_stack(s: &mut GameState, permanent: ObjectId) {
    let Some(obj) = s.object(permanent) else {
        return;
    };
    if obj.alternative_cost_paid != Some(AlternativeCost::Warp) {
        return;
    }
    let controller = obj.controller;
    let source_name = s.name_of(permanent);
    s.delayed_triggers.push(DelayedTrigger {
        outer_roles: Default::default(),
        source_found: None,
        key: None,
        origin: s.resolving_origin(),
        controller,
        source: permanent,
        source_name,
        at: DelayedAt::NextEndStep,
        targets: vec![Target::Object(permanent)],
        effect: Effect::WarpExile(Objects::Target(0)),
        this_turn: false,
        x: 0,
        source_transformations: None,
        target_specs: vec![],
        created_turn: s.turn.number,
    });
}

/// Rules 702.185a-b: warp's delayed triggered ability exiles the permanent
/// if it's still on the battlefield (603.7c); the card becomes a warped
/// card in exile its owner may cast after this turn. Returns what was
/// exiled.
pub(crate) fn exile(s: &mut GameState, permanents: Vec<ObjectId>) -> Vec<ObjectId> {
    let turn = s.turn.number;
    let mut exiled = vec![];
    for id in permanents {
        if !s.object(id).is_some_and(|o| o.is_on_battlefield()) {
            continue;
        }
        s.log(msg!("log-exiled-warp", card = s.name_arg(id)));
        if let Some(new) = zones::move_object(s, id, Zone::Exile)
            && let Some(o) = s.object_mut(new)
            && o.zone == Zone::Exile
        {
            if !o.card.is_token {
                o.warped_turn = Some(turn);
            }
            exiled.push(new);
        }
    }
    exiled
}
