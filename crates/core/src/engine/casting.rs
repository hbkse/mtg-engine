//! Playing lands (rule 305), casting spells (rule 601) and activating
//! abilities (rules 602, 605, 606).
//!
//! Rules implemented here:
//! - 305.1-305.3, 505.6b, 116.2a, 117.1c: one land per turn (plus
//!   "additional land" effects, 305.2a), main phase, empty stack, your own
//!   turn, not using the stack.
//! - 601.2 / 601.2a-c, 601.2f-i: the casting process, as one action; 601.2e / 601.6 / 734.1: an
//!   illegal cast is rejected before anything changes; 601.3, 117.1a,
//!   505.6a, 304.1, 307.1, 702.8a: when a spell may be cast; 700.2a: the
//!   mode of a modal spell is chosen as it's cast; 303.4a / 702.5a: an Aura
//!   spell targets what its enchant ability allows.
//! - 118.7 / 118.7a: cost reductions apply to the generic part of the cost
//!   (affinity 702.41a, "costs {1} less"); 118.8: additional costs; 118.9 /
//!   118.9a: an alternative cost (flashback, 702.34a) replaces the mana cost.
//! - 602.1-602.2 (activation: cost, targets, payment), 602.2a (the ability
//!   becomes an object on the stack controlled by the activator), 602.5a
//!   ({T} abilities and summoning sickness), 602.5b ("activate only once
//!   each turn"), 602.5d ("activate only as a sorcery"), 117.1b.
//! - 605.1a (what makes a mana ability), 605.3a-c (activated with priority
//!   or while paying; no stack; resolves at once), 117.1d, 106.12 (tapping
//!   for mana).
//! - 606.1-606.4, 606.6: loyalty abilities: sorcery timing, once per
//!   permanent per turn, the cost is adding or removing loyalty counters.
//! - 702.6a: equip is an activated ability; 702.33a-e: kicker as an
//!   additional cost.

mod activating;
mod costs;
mod mana_abilities;
mod payment;
mod playing;
mod timing;

use crate::ability::{Ability, Cost, Instead, Keyword, ProposedEvent, StaticAbility};
use crate::action::{AdditionalCost, AlternativeCost, Payment};
use crate::effect::Effect;
use crate::engine::asker::Asker;
use crate::engine::costs::{
    CostFor, CostPayer, cant_pay_life, check_sacrifice_ban, sacrifice_bans,
};
use crate::engine::resolve::condition_holds_with;
use crate::engine::{history, tap_to_pay, targets, triggers, zones};
use crate::error::InvalidAction;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::{ManaCost, ManaType};
use crate::mechanics::assist::Assisted;
use crate::stack::{StackEntry, StackSource, TargetedBy};
use crate::state::{GameState, ResolutionContext};
use crate::target::{ObjectFilter, Target, TargetSpec};
use crate::zone::Zone;
use activating::{ActivationThrough, activate_ability_through, reduce_activation_cost};
pub(crate) use activating::{
    activate_ability, activation_costs_before_mana, activation_mana_value, activations_left,
    can_activate_tap_abilities, costs_added_to_activation, costs_added_to_casting,
    loyalty_activation_statics, mode_chosen_before, mode_chosen_this_turn, spell_mana_value,
};
pub(crate) use costs::{
    abilities_as_cast, chosen_options, counters_for_mana_paid, increase_generic,
    life_for_reduction_offers, mana_costs_of, mana_for_counters_offers, mode_span, named_for_costs,
    objects_paid, pay_special_action_mana, phyrexian_payment, reduce_by_mana, reduce_generic,
    reduce_generic_with_x, symbols_paid_with_life, take_special_action,
};
use costs::{
    add_or_pay_mana, all_active_statics, allowed_alternative_cost, being_cast,
    chosen_creature_type_for_cost, cost_names_object, cost_statics, exiled_from_graveyards_since,
    granted_to_cast_spell, granted_to_spell, more_modes_as_proposed, next_spell_permission,
    one_of_named, targeting_life_costs, total_cost, with_declared_costs,
};
pub(crate) use mana_abilities::{
    TriggeredManaChoices, activate_mana_sources, activate_mana_sources_on_stack, activated_ability,
    check_not_given_up, chooses_mana_player, forced_play_mana, is_activator,
    mana_ability_choice_of, mana_ability_choose, mana_left_from, objects_paying,
    optional_triggered_mana, tapped_mana_is_for_spells, triggered_mana_asked,
    triggered_type_choices,
};
use mana_abilities::{
    activate_mana_sources_paying, check_mana_choice, mana_ability_choice, mana_ability_player,
    mana_chosen, mana_combination, mana_spent_from, own_mana_choice, resolve_mana_ability,
    triggered_mana_choices,
};
use payment::{
    ASKS_TOTAL, Announced, COST, LIFE_PAYABLE, STAGE, TARGETS_ASKED, any_type_for_one,
    apply_mana_riders, mana_rider_triggers, note_stage, note_unpaid,
};
pub(crate) use payment::{
    AbilityPayKind, CastingStage, PaymentPurpose, PoolChoice, WHICH_MANA, casting_cost,
    choices_of_mana, could_be_cast_as, how_far, least_mana_to_activate, mana_still_needed,
    note_choice, note_targets_asked, pay_from_pool, pay_from_pool_from, restricted_mana,
    spendable_as_though, total_cost_of, usable_mana, with_from_pool, with_life_payable,
    with_unpaid,
};
pub use payment::{CastingCost, ManaNeeded};
use playing::{for_the_game, not_permitted_by, play_permissions, use_play_permission};
pub(crate) use playing::{grant_for_the_game, may_play_land_now, permission_sources, play_land};
use timing::{
    CastFrom, cant_play_from_hand, cast_by_own_flash, check_may_begin_casting, is_own_flash,
    lets_it_be_cast, own_permission, split_second_check,
};
pub(crate) use timing::{
    asks_creature_type, could_begin_to_cast_from_hand, may_cast_from_its_zone,
    may_cast_without_paying, may_choose_own_flash, needs_targets_for_flash, sorcery_timing_ok,
};

/// Rule 601.3: a card may be cast from a zone other than its owner's hand
/// only if an effect allows it: a play permission (with its condition, if
/// any), flashback (702.34a), a static ability, "cast this from your
/// graveyard by [costs]", or another keyword or designation (plot
/// 702.170d, warp 702.185a, mayhem 702.187b, airbend 701.65a, foretell
/// 702.143a, ...). Also checks that "without paying its mana cost" (118.9)
/// is allowed, and that a permission requiring "pay life equal to its mana
/// value rather than pay its mana cost" (118.9b) is followed.
fn cast_from(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
    x: u32,
    payment: &Payment,
    permanent_type: Option<crate::card::CardType>,
) -> Result<CastFrom, InvalidAction> {
    let _layers = s.layer_session();
    let obj = s.object(card).ok_or(InvalidAction::NoSuchObject(card))?;
    let zone = obj.zone;
    // "Players can't cast spells from [zone]" (a restriction beats any
    // permission, rule 101.2). Rule 601.3e: judged by the spell it would
    // be: an Adventure, an Omen or a back face is already the card's face
    // here; one cast face down has the face-down characteristics (708.4),
    // not those of a card exiled face down (406.3a).
    let as_spell = match obj.face_down_as {
        Some(_) => Some(obj.copiable_values()),
        None => s.characteristics_arc(card),
    };
    let forbidden = as_spell.is_some_and(|as_spell| {
        s.static_sources().any(|o| {
            s.active_statics(o).iter().any(|st| {
                matches!(st, StaticAbility::CantCastFrom { filter, casters }
                    if GameState::who_ok(*casters, player, o.controller) && targets::object_matches_as(s, filter, card, &as_spell, Asker::new(o.controller, Some(o.id))))
            })
        })
    });
    if forbidden {
        return Err(InvalidAction::WrongZone { object: card });
    }
    let from_hand = zone == Zone::Hand(player);
    // Rules 601.2a / 101.2: "you can't play cards from your hand".
    if from_hand && cant_play_from_hand(s, player) {
        return Err(InvalidAction::WrongZone { object: card });
    }
    // Keywords and designations letting it be cast from here: flashback
    // (702.34a), plot (702.170d), a prepared permanent's prepare spell
    // (723.3c), warp, mayhem, airbend, foretell.
    let mechanic = crate::mechanics::cast_permission(s, player, obj, payment)?;
    // Rule 601.3: the player may have named which of the effects letting
    // them cast it they cast it by (the card itself, for its own ability).
    let named = s.named_permission(card);
    let mechanic = match named {
        Some(source) if source != card && mechanic.is_some() => {
            // One that lets it be cast whatever is paid is set aside; a cost
            // that is its own way to cast it (flashback, 702.34a) isn't paid
            // by another's permission.
            let any_payment = Payment::default();
            let whatever_is_paid = payment.alternative
                == Some(AlternativeCost::WithoutPayingManaCost)
                || crate::mechanics::cast_permission(s, player, obj, &any_payment)?.is_some();
            if !whatever_is_paid {
                return Err(not_permitted_by(s, card, named));
            }
            None
        }
        _ => mechanic,
    };
    // Rule 608.2g: a card offered by the resolving effect is cast by it
    // (on its terms alone) even from the hand.
    let offered_now = matches!(
        &s.pending,
        Some(crate::state::Decision::EffectChoice {
            choice: crate::state::EffectChoice::CastIfAble { card: c, or, .. },
            ..
        }) if *c == card || or.contains(&card)
    ) || matches!(
        &s.pending,
        Some(crate::state::Decision::EffectChoice {
            choice: crate::state::EffectChoice::CastAnyOf { cards, .. },
            ..
        }) if cards.contains(&card)
    );
    // Rule 601.2a: from the hand, unless another permission was named.
    let by_rule = from_hand && named.is_none() && !offered_now;
    // Rules 601.3 / 118.9: of the static abilities letting `player` cast
    // it from here (judged as proposed, with the X chosen, 601.3b), the one
    // they cast it by: one whose terms fit the payment (a free one only
    // when it's cast without paying its mana cost and nothing else lets it
    // be, one requiring life only when paying life), preferring one that
    // isn't limited to once each turn, so an ordinary cast doesn't use up
    // "once during each of your turns, you may cast a spell ... without
    // paying its mana cost".
    let by_static = {
        let paying = |a| payment.alternative == Some(a);
        let free_other = mechanic.as_ref().is_some_and(|m| m.free)
            || may_cast_without_paying(s, player, card, &obj.card, zone)
            || play_permissions(s, player, card).any(|p| p.free);
        let needs_free = paying(AlternativeCost::WithoutPayingManaCost) && !free_other;
        let life = paying(AlternativeCost::LifeEqualToManaValue);
        let now_only_with_flash = !sorcery_timing_ok(s, player);
        let permissions = s.static_play_permissions_as_proposed(player, card, Some(x));
        if permissions.len() > 1 {
            crate::lookups::step_now(s, |now| now.is_main());
        }
        permissions.into_iter().min_by_key(|p| {
            (
                (needs_free && !p.free) || p.life_for_mana_value != life,
                // Rule 601.3: one that lets it be the permanent type
                // named.
                permanent_type.is_some_and(|t| {
                    !p.permanent_types.is_empty() && !p.permanent_types.contains(&t)
                }),
                // One that allows casting it now.
                now_only_with_flash && !p.as_though_flash,
                p.free != needs_free,
                p.once_each_turn,
                // Rule 601.2f: the one that makes it cost least.
                std::cmp::Reverse(p.less),
            )
        })
    };
    // Rules 601.3 / 118.9: of the effects letting `player` cast it from
    // here, the one they cast it by: the first whose terms allow the cast
    // as proposed (its alternative cost, its mana value and kind of spell),
    // judged below; else the first, which refuses it.
    let free_elsewhere_than_static = mechanic.as_ref().is_some_and(|m| m.free)
        || may_cast_without_paying(s, player, card, &obj.card, zone);
    let free_elsewhere = by_static.as_ref().is_some_and(|p| p.free) || free_elsewhere_than_static;
    let by_effect = !by_rule && mechanic.is_none();
    let allows = |p: &crate::state::PlayPermission| {
        let by_it = by_effect;
        let def = obj.copiable_values();
        let x_count = def.mana_cost.as_ref().map_or(0, |c| c.x_count());
        let paying = |a| payment.alternative == Some(a);
        (!paying(AlternativeCost::WithoutPayingManaCost) || p.free || free_elsewhere)
            && !(by_it
                && p.spell_max_mana_value
                    .is_some_and(|max| def.mana_value() + x * x_count > max))
            && !(by_it
                && p.spells.as_ref().is_some_and(|spells| {
                    !targets::matches_as_cast(
                        s,
                        spells,
                        &def,
                        player,
                        card,
                        zone,
                        Asker::new(player, p.source).proposing(card, x),
                    )
                }))
            && !(by_it && !p.one_of_each_type.is_empty() && p.types_castable_as(&def).is_empty())
            && (!by_it
                || (p.life_for_mana_value == paying(AlternativeCost::LifeEqualToManaValue)
                    && p.waterbend_for_mana_value == paying(AlternativeCost::WaterbendManaValue)))
    };
    // Rules 601.3 / 118.9: "you may cast it without paying its mana cost"
    // lets it be cast from there only that way, not for its mana cost nor
    // another alternative cost (118.9a).
    let paying_free = payment.alternative == Some(AlternativeCost::WithoutPayingManaCost);
    let lets_it_be_cast = |p: &&crate::state::PlayPermission| paying_free || !p.free || !by_effect;
    // Of several that allow it, one that isn't shared with other cards ("a
    // spell from among those cards") first, so as not to use that up.
    let permission = play_permissions(s, player, card)
        .filter(lets_it_be_cast)
        .filter(|p| allows(p))
        .min_by_key(|p| p.group.is_some())
        .or_else(|| play_permissions(s, player, card).find(lets_it_be_cast));
    let by_static = by_static.filter(|p| paying_free || !p.free);
    // Rules 406.3b / 601.3f: a face-down card in exile is cast only by a
    // player an effect lets look at it and cast it (a play permission, or
    // foretell, 702.143a, or a static ability letting a player who may
    // look at it play it: "you may play ... from among the cards exiled
    // with this permanent"); the spell then has the card's own
    // characteristics.
    // A card turned face down only to be cast that way (708.4) was face up
    // there.
    if (obj.turned_up_to_play || (obj.face_down && obj.face_down_as.is_none()))
        && zone == Zone::Exile
        && permission.is_none()
        && mechanic.is_none()
        && !(by_static.is_some() && s.visible_to(card, player))
    {
        return Err(InvalidAction::WrongZone { object: card });
    }
    // Rule 601.3: with its own permission asking nothing more, a card doesn't
    // use up a static one that's limited each turn (unless it's cast on that
    // one's terms: for free, or as the permanent type named).
    let limited = by_static.as_ref().is_some_and(|p| {
        (p.once_each_turn || !p.permanent_types.is_empty())
            && permanent_type.is_none()
            && !(payment.alternative == Some(AlternativeCost::WithoutPayingManaCost)
                && !free_elsewhere_than_static)
    });
    // Rules 601.3 / 118.8: "you may cast this card from your graveyard by
    // [costs] in addition to paying its other costs", when nothing else
    // lets it be cast from there; with costs of its own, not even a limited
    // permission.
    let graveyard_costs = if named.is_none_or(|n| n == card)
        && permission.is_none()
        && (by_static.is_none() || limited)
        && mechanic.is_none()
    {
        own_permission(s, player, obj).filter(|costs| by_static.is_none() || costs.is_empty())
    } else {
        None
    };
    if !(by_rule
        || permission.is_some()
        || graveyard_costs.is_some()
        || by_static.is_some()
        || mechanic.is_some())
    {
        return Err(not_permitted_by(s, card, named));
    }
    // Rules 118.9 / 601.3: a static ability (or the next matching spell's,
    // 611.2f) letting the spell be cast without paying its mana cost,
    // wherever it's cast from.
    let free_by_rule = may_cast_without_paying(s, player, card, &obj.card, zone);
    // Rule 118.9: "without paying its mana cost" needs an effect allowing it.
    if payment.alternative == Some(AlternativeCost::WithoutPayingManaCost) {
        let allowed = permission.is_some_and(|p| p.free)
            || by_static.as_ref().is_some_and(|p| p.free)
            || mechanic.as_ref().is_some_and(|m| m.free)
            || free_by_rule;
        if !allowed {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-no-free-cast"),
            });
        }
    }
    // Rules 118.9 / 118.9b: "if you cast a spell this way, pay life equal
    // to its mana value rather than pay its mana cost": the alternative
    // cost the permission requires when it's what lets the card be cast.
    let by_permission = by_effect && permission.is_some(); // Rules 701.57a / 601.2b-c: "if the resulting spell's mana value is N
    // or less": the spell as proposed (its face or inset spell, X chosen).
    if by_permission && let Some(max) = permission.and_then(|p| p.spell_max_mana_value) {
        let def = obj.copiable_values();
        let x_count = def.mana_cost.as_ref().map_or(0, |c| c.x_count());
        if def.mana_value() + x * x_count > max {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-cast-max-mana-value", max = max),
            });
        }
    }
    // Rule 601.3: "you may cast an instant or sorcery spell from among
    // them": the spell as proposed (an Adventure as its inset spell, 716.3).
    if by_permission
        && let Some(p) = permission
        && let Some(spells) = &p.spells
    {
        let def = obj.copiable_values();
        if !targets::matches_as_cast(
            s,
            spells,
            &def,
            player,
            card,
            zone,
            Asker::new(player, p.source).proposing(card, x),
        ) {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!(
                    "errors-cant-cast-this-way",
                    card = crate::i18n::Arg::name(&def.name)
                ),
            });
        }
    }
    // A static permission ("you may play cards from the top of your
    // library. If you cast a spell this way, ...") when it alone lets the
    // card be cast from here.
    let by_static_only = !by_rule
        && mechanic.is_none()
        && permission.is_none()
        && graveyard_costs.is_none()
        && by_static.as_ref().is_some_and(|p| p.life_for_mana_value);
    // Rules 118.9b / 701.67a: likewise "by waterbending {X} rather than
    // paying its mana cost, where X is its mana value".
    for (required, alternative, what) in [
        (
            (by_permission && permission.is_some_and(|p| p.life_for_mana_value)) || by_static_only,
            AlternativeCost::LifeEqualToManaValue,
            crate::i18n::msg!("errors-by-life-equal-mana-value"),
        ),
        (
            by_permission && permission.is_some_and(|p| p.waterbend_for_mana_value),
            AlternativeCost::WaterbendManaValue,
            crate::i18n::msg!("errors-by-waterbending-mana-value"),
        ),
    ] {
        let paying = payment.alternative == Some(alternative);
        if required && !paying {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-cast-this-way-by", way = what.clone()),
            });
        }
        if paying && !required {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-nothing-lets-cast-by", way = what),
            });
        }
    }
    // Rule 601.3: a static permission is used (once each turn, a permanent
    // type recorded) only when it's what allows this cast: the card
    // couldn't be cast from here otherwise, or it lets it be cast without
    // paying its mana cost and nothing else does.
    let cast_otherwise =
        by_rule || permission.is_some() || graveyard_costs.is_some() || mechanic.is_some();
    let free_otherwise = permission.is_some_and(|p| p.free)
        || mechanic.as_ref().is_some_and(|m| m.free)
        || free_by_rule;
    let free = payment.alternative == Some(AlternativeCost::WithoutPayingManaCost);
    let by_static = by_static.filter(|_| !cast_otherwise || (free && !free_otherwise));
    // Rule 601.3 (Muldrotha: "if a card has multiple permanent types,
    // choose one as you play it"): the type named, one of those still
    // unused; with only one there's nothing to choose. Likewise by a
    // resolved effect ("for each nonland card type, you may cast a spell of
    // that type"), of the spell's types as proposed.
    let by_effect_types = permission
        .filter(|p| by_permission && !p.one_of_each_type.is_empty())
        .map(|p| p.types_castable_as(&obj.copiable_values()));
    let types = match by_effect_types {
        Some(types) => Some(types),
        None => by_static
            .as_ref()
            .map(|p| p.permanent_types.clone())
            .filter(|types| !types.is_empty()),
    };
    let permanent_type = match types.as_deref() {
        None => None,
        Some(types) => match permanent_type {
            Some(t) if types.contains(&t) => Some(t),
            Some(_) => {
                return Err(InvalidAction::InvalidChoice {
                    reason: crate::i18n::msg!("errors-permanent-type-used"),
                });
            }
            None if types.is_empty() => {
                return Err(InvalidAction::InvalidChoice {
                    reason: crate::i18n::msg!("errors-permanent-type-used"),
                });
            }
            None if types.len() == 1 => Some(types[0]),
            None => {
                return Err(InvalidAction::InvalidChoice {
                    reason: crate::i18n::msg!("errors-choose-permanent-type"),
                });
            }
        },
    };
    let mut permission_costs = match (&graveyard_costs, &by_static) {
        (Some(costs), _) => costs.clone(),
        (None, Some(p)) => p.additional_costs.clone(),
        (None, None) => vec![],
    };
    // Rules 601.3 / 118.8: the costs of the keyword it's cast with
    // (jump-start's discard, 702.133a).
    if let Some(m) = &mechanic {
        permission_costs.extend(m.additional_costs.iter().cloned());
    }
    // Rule 702.127a: an aftermath half cast from any graveyard (by any
    // permission) is exiled as it leaves the stack, too.
    let exiled_leaving_stack = mechanic.as_ref().is_some_and(|m| m.exiled_leaving_stack)
        || crate::mechanics::aftermath::cast_from_a_graveyard(s, obj);
    // Rules 614.1a / 400.7h: "if a spell cast this way would be put into a
    // graveyard, exile it instead", when the static ability is what lets it
    // be cast from here.
    let exiled_by_static = by_static
        .as_ref()
        .is_some_and(|p| p.exiled_instead_of_graveyard)
        && !by_rule
        && mechanic.is_none()
        && permission.is_none()
        && graveyard_costs.is_none();
    // Rule 601.3: the play permission is what it's cast by when no keyword
    // or static ability is.
    let by_permission = permission
        .filter(|_| mechanic.is_none() && by_static.is_none() && graveyard_costs.is_none());
    // "You may cast this card from your graveyard [by paying ...]".
    let by_its_permission = graveyard_costs.is_some()
        || (mechanic.is_some()
            && matches!(zone, Zone::Graveyard(_))
            && payment.alternative.is_some_and(|a| {
                s.ability_list(card)
                    .contains(&Ability::CastFromGraveyardUsing(a))
            }));
    Ok(CastFrom {
        by_its_permission,
        from_hand,
        by_permission: by_permission.is_some(),
        permission_group: by_permission.and_then(|p| p.group),
        by_static,
        permission_costs,
        exiled_by_static,
        exiled_leaving_stack,
        permanent_type,
    })
}

/// Rules 701.5 / 701.5a-b: to cast a spell (or a card, as a spell) is to
/// take it from its zone, put it on the stack and pay its costs.
/// Casts a spell (rule 601.2). With `during_resolution`, an effect of a
/// resolving spell or ability instructs or allows the cast (rule 608.2g):
/// the spell is cast by following 601.2a-i, but no timing permission is
/// needed (that's what the effect gives), and nobody receives priority
/// afterwards (the caller continues the resolution).
#[allow(clippy::too_many_arguments)]
pub(crate) fn cast_spell(
    s: &mut GameState,
    player: PlayerId,
    card: ObjectId,
    targets: Vec<Target>,
    x: u32,
    payment: &Payment,
    mode: Option<usize>,
    modes: Vec<usize>,
    back_face: bool,
    during_resolution: bool,
    adventure: bool,
    permanent_type: Option<crate::card::CardType>,
) -> Result<(), InvalidAction> {
    // Rules 702.34a / 702.180a / 702.196a: cast with flashback or its
    // harmonize or beam me up cost paid, the card is exiled whenever it
    // would leave the stack.
    let flashback = matches!(
        payment.alternative,
        Some(AlternativeCost::Flashback | AlternativeCost::Harmonize | AlternativeCost::BeamMeUp)
    );
    // Rule 118.8b: the optional additional cost is paid.
    let optional_cost = payment.additional.contains(&AdditionalCost::OptionalCost);
    crate::mechanics::face_down::turn_up_to_play(s, player, card);
    // Rules 712.8b-c: the caster chose the back face of a modal
    // double-faced card; only that face is evaluated from here on (an
    // illegal cast is undone with everything else, 734.1).
    if back_face {
        crate::mechanics::double_faced::cast_back_face(s, card)?;
    }
    // Rules 702.146a / 712.8a: cast with disturb, the card is cast
    // transformed; only its back face is evaluated from here on.
    crate::mechanics::disturb::begin_casting(s, player, card, payment)?;
    // Rules 702.162a / 712.8a: likewise cast converted.
    crate::mechanics::more_than_meets_the_eye::begin_casting(s, card, payment)?;
    // Rules 702.148a-b: cast for its cleave cost, the card has its
    // cleaved text; only that is evaluated from here on.
    crate::mechanics::cleave::begin_casting(s, card, payment)?;
    // Rules 716.3 / 716.3a / 721.3 / 721.3a / 601.3e: cast as an Adventure
    // or an Omen, the card has the inset spell's characteristics from the
    // proposal on, and only those are evaluated to see if it can be cast.
    let adventure = if adventure {
        Some(crate::mechanics::inset_spell::begin_casting(s, card)?)
    } else {
        None
    };
    // Rules 708.4 / 702.37c / 702.168b: cast face down, the card is turned
    // face down first; only the face-down characteristics are evaluated.
    crate::mechanics::face_down::begin_casting(s, card, payment)?;
    // Rules 702.103a-b / 702.103d: cast bestowed, the card is a bestowed
    // Aura spell from the proposal on; only those characteristics are
    // evaluated to see if it can be cast.
    crate::mechanics::bestow::begin_casting(s, card, payment)?;
    // Rule 702.140a: cast for its mutate cost, it's a mutating creature
    // spell.
    crate::mechanics::mutate::begin_casting(s, card, payment);
    // Rules 702.47a-c / 601.2b: the cards spliced onto it are revealed, and
    // it has their text too.
    crate::mechanics::splice::begin_casting(s, player, card, payment)?;
    let obj = s.object(card).ok_or(InvalidAction::NoSuchObject(card))?;
    let def = if obj.bestowed {
        std::sync::Arc::new(crate::mechanics::bestow::bestowed(&obj.copiable_values()))
    } else {
        obj.copiable_values()
    };
    let def = super::text::as_cast(s, &def);
    // Rule 300.2a: an object that's both a land and another card type
    // (an artifact land, Dryad Arbor) can only be played as a land.
    if def.is_land() {
        return Err(InvalidAction::CannotCastLand { object: card });
    }
    // A card whose identity isn't known has nothing to cast.
    if def.unknown {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-unknown-card"),
        });
    }
    let from = cast_from(s, player, card, x, payment, permanent_type);
    if STAGE.get().is_some() && lets_it_be_cast(s, player, card, &def, payment, from.as_ref().err())
    {
        note_stage(CastingStage::Let);
    }
    let from = from?;
    // Rule 601.3: cast some other way (flashback, say), it isn't "a spell
    // cast this way", and leaves the permission to the other cards it was
    // given for.
    if !from.by_permission {
        s.play_permissions
            .retain(|p| !(p.player == player && p.card == card));
    }
    // Rule 601.2a: the card is on the stack by the time its costs are paid
    // (601.2h), so no cost can discard, exile, reveal or otherwise use the
    // card being cast from the zone it's cast from.
    if payment
        .additional
        .iter()
        .chain(payment.mana_sources.iter().flat_map(|m| &m.costs))
        .any(|c| cost_names_object(c, card))
        || payment.mana_sources.iter().any(|m| m.source == card)
    {
        return Err(InvalidAction::CannotPayCost {
            reason: crate::i18n::msg!(
                "errors-cost-names-the-spell",
                card = crate::i18n::Arg::name(&def.name)
            ),
        });
    }
    check_may_begin_casting(
        s,
        player,
        card,
        &def,
        x,
        payment,
        &targets,
        during_resolution,
    )?;
    let by_own_flash = cast_by_own_flash(
        s,
        player,
        card,
        &def,
        x,
        payment,
        &targets,
        during_resolution,
    );
    // Rule 601.2b: "choose a creature type" as part of a cost: the type
    // named in the payment is the spell's chosen type, for its other costs
    // (the card being cast is their "this") and as it resolves.
    let chosen_type = chosen_creature_type_for_cost(&def, payment, optional_cost)?;
    if let Some(t) = &chosen_type
        && let Some(o) = s.object_mut(card)
    {
        o.chosen_creature_type = Some(t.clone());
    }
    let chosen_modes: Vec<usize> = mode.into_iter().chain(modes.iter().copied()).collect();
    let (cost, cost_has_x, kicked, keyword_costs) = total_cost(
        s,
        &def,
        card,
        player,
        payment,
        Announced(&targets),
        &chosen_modes,
        x,
        from.by_static.as_ref().map_or(0, |p| p.less),
    )?;
    // Rules 601.2b / 702.33d: the kicker costs announced are known while
    // the spell's mana is paid ("spend this mana only to cast a kicked
    // spell", 601.2h); 106.6 / 702.146a: so is the alternative cost
    // chosen ("only to pay a disturb cost"), and both while "cast this
    // spell only" is judged ("if you cast this spell this way, X can't be
    // 0").
    if let Some(o) = s.object_mut(card) {
        o.kicked_with = kicked;
        o.alternative_cost_paid = payment.alternative;
    }
    // Rules 604.6 / 506.8: "cast this spell only [during combat ...]";
    // 601.2b: judged with the X and the kicker costs announced ("X can't
    // be greater than ...", "Kicker {X}. X can't be 0", 702.33a).
    let mut cast_only_ctx = ResolutionContext::new(player, card);
    cast_only_ctx.x = x;
    cast_only_ctx.kicked = kicked;
    // Rule 107.3c: X defined by the text, whether or not a cost with {X}
    // is paid.
    let x_is = def.abilities.iter().find_map(|a| match a {
        Ability::CastOnly(crate::effect::Condition::XIs(n)) => {
            Some(crate::engine::resolve::amount(s, &cast_only_ctx, n).max(0) as u32)
        }
        _ => None,
    });
    if !cost_has_x && x == 0 {
        cast_only_ctx.x = x_is.unwrap_or(x);
    }
    for a in &def.abilities {
        if let Ability::CastOnly(condition) = a
            && !condition_holds_with(s, condition, &cast_only_ctx)
        {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!(
                    "errors-cant-be-cast-now",
                    card = crate::i18n::Arg::name(&def.name)
                ),
            });
        }
    }
    note_stage(CastingStage::Begun);
    let min_x = crate::mechanics::offered_min_x(s, card);
    if x < min_x {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-x-at-least", min = min_x),
        });
    }
    // Rule 118.9: the permanent allowing the alternative cost, found while
    // the card is still where it's cast from.
    let allowed_by = match payment.alternative {
        Some(AlternativeCost::Allowed) => allowed_alternative_cost(s, player, card, payment)?.by,
        _ => None,
    };
    // Rules 118.8 / 601.2b: optional non-mana additional costs of keywords
    // the spell has as it's cast (610.5: granted ones included).
    let as_cast = abilities_as_cast(s, &def, card, player);
    let declared = crate::mechanics::declared_costs(s, player, card, &as_cast, payment, x)?;
    // Rule 601.2f: reductions the declared costs make (harmonize's tapped
    // creature, 702.180a).
    let cost = crate::mechanics::declared_cost_reductions(s, &declared, cost, x);
    let payable_with_life = if COST.get().is_some() {
        cost.life_symbols(&s.life_for_mana(player)).len()
    } else {
        0
    };
    // Rules 107.4f / 118.13 / 118.13a: the symbols the player pays with
    // life, as chosen when proposing the spell (601.2f).
    let phyrexian_symbols = symbols_paid_with_life(s, player, &cost, payment)?
        .iter()
        .filter(|symbol| symbol.is_phyrexian())
        .count() as u32;
    let (cost, phyrexian_life) =
        phyrexian_payment(s, player, &cost, payment, CostFor::SpellOrAbility)?;
    // Rules 701.67a-b: the generic mana of the spell's waterbend costs,
    // which permanents tapped for waterbend may pay (an X in it being the
    // value chosen, 107.3).
    let mut waterbend = crate::mechanics::waterbend::spell_waterbend_costs(&def, optional_cost);
    waterbend.extend(keyword_costs.iter().filter_map(|c| match c {
        Cost::Waterbend(m) => Some(m.clone()),
        _ => None,
    }));
    let waterbend_generic: u32 = waterbend
        .iter()
        .map(|m| tap_to_pay::with_x(m, x).generic())
        .sum();
    // Rule 107.3a: X is chosen only for a cost that has one: the mana cost
    // being paid (107.3b: not when it isn't paid), or an additional cost
    // such as "pay X life", "blight X", "waterbend {X}" or "sacrifice a
    // creature with mana value X".
    // Rule 702.153a: casualty X's X, when it's paid.
    let x_in_additional_cost = def.additional_cost_has_x()
        || waterbend.iter().any(|m| m.x_count() > 0)
        || declared.casualty_x_paid()
        // The rest of a keyword's alternative cost with an X ("Flashback—
        // {3}{R}, Remove X loyalty counters from among planeswalkers you
        // control", "Flashback—{R}{R}, Discard X cards").
        || keyword_costs.iter().any(Cost::has_x);
    if !cost_has_x && cost.x_count() == 0 && x > 0 && !x_in_additional_cost {
        return Err(InvalidAction::UnexpectedX { x });
    }
    let x = x_is.unwrap_or(x);
    // Rules 106.6 / 107.3: whether the total cost contains {X}, for mana
    // spendable only on such costs.
    let cost_contains_x = cost_has_x || cost.contains_x();
    // Rules 107.3 / 601.2h: which of the colors allowed pay the X, when the
    // player says.
    let cost = if payment.x_colors.is_empty() {
        cost
    } else {
        cost.with_x_colors(&payment.x_colors)
            .ok_or_else(|| InvalidAction::CannotPayCost {
                reason: crate::i18n::msg!("errors-x-colors"),
            })?
    };
    // Rules 107.3 / 601.2f: in the total cost, {X} is the number chosen, so
    // convoke, improvise, delve and waterbending (below) may pay for it too.
    let cost = tap_to_pay::with_x(&cost, x);
    // Rules 702.51b / 702.126b / 702.66b: convoke, improvise and delve (and
    // waterbending, 701.67b) apply once the total cost is determined.
    let cost =
        tap_to_pay::reduce_spell_cost(s, player, &as_cast, cost, payment, waterbend_generic)?;
    // (Rule 702.132a: another player may pay for part of it with assist.)
    if COST.get().is_some()
        && !as_cast
            .iter()
            .any(|a| matches!(a, Ability::Keyword(Keyword::Assist)))
    {
        COST.set(Some(Some(CastingCost {
            mana: crate::mana::ManaPool::fewest_to_pay(&cost, x),
            payable_with_life,
            by_targets: TARGETS_ASKED.get(),
            of_one_type: ManaType::ALL.map(|kind| match kind.color() {
                Some(color) => cost.colored_requirement(color),
                None => cost.colorless_requirement(),
            }),
        })));
        if ASKS_TOTAL.get() {
            // As it will be once it's paid for (601.2a).
            let mut paying = s.clone();
            if let Some(o) = paying.object_mut(card) {
                o.x = x;
            }
            zones::begin_to_pay_for(&mut paying, card);
            let purpose = PaymentPurpose::Spell(card);
            note_unpaid(&paying, player, purpose, &cost, cost_contains_x, x);
        }
    }
    // Rule 601.2b: a modal spell needs its mode chosen (700.2a); 601.2c:
    // choose targets, which for an Aura come from its enchant ability
    // (303.4a, 702.5a) and for a modal spell from the chosen mode.
    // Rule 700.2d: or the modes chosen, each at most once unless the spell
    // says otherwise.
    let teamwork = crate::mechanics::teamwork::declares(payment);
    let now: &GameState = s;
    let more = more_modes_as_proposed(now, &def, card, player, x, kicked, payment);
    // Rules 700.2d / 107.3a: "choose X" is as many modes as the X announced.
    if def.spell_ability().is_some_and(|sa| sa.choose_x) && modes.len() != x as usize {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-choose-n-modes", n = x),
        });
    }
    let specs = if modes.is_empty() {
        // One mode is enough only if "one or more" allows it.
        if let Some((min, n)) = more.filter(|(min, _)| *min > 1) {
            return Err(InvalidAction::InvalidChoice {
                reason: if min == n {
                    crate::i18n::msg!("errors-choose-n-modes", n = n)
                } else {
                    crate::i18n::msg!("errors-choose-modes-range", min = min, max = n)
                },
            });
        }
        match s.object(card).and_then(crate::mechanics::mutate::targets) {
            Some(target) => target,
            None => def.cast_target_specs(mode)?,
        }
    } else if mode.is_some() {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-one-mode-or-several"),
        });
    } else {
        def.cast_target_specs_for_modes(&modes, more.is_some())?
    };
    // Rules 702.33g / 702.194c / 601.2c: targets that depend on kicker or
    // teamwork are chosen only if it's kicked or cast using teamwork (and
    // those a kicked or teamwork version replaces only if not). Targets that depend on kicker are chosen only
    // if it's kicked (and those a kicked version replaces only if not).
    // Rule 702.174m: targets of a part that needs the gift promised are
    // chosen only if it was.
    let gift_promised = payment
        .additional
        .iter()
        .any(|c| matches!(c, AdditionalCost::Gift(_)));
    // Rule 702.166d: targets of a part that needs the spell bargained (its
    // optional additional cost paid) are chosen only if it is.
    let optional_cost = payment.additional.contains(&AdditionalCost::OptionalCost);
    let specs: Vec<TargetSpec> = specs
        .into_iter()
        .filter(|t| t.kicked.is_none_or(|k| k == (kicked > 0)))
        .filter(|t| t.gift.is_none_or(|g| g == gift_promised))
        .filter(|t| t.teamwork.is_none_or(|w| w == teamwork))
        .filter(|t| t.optional_cost.is_none_or(|o| o == optional_cost))
        // Rules 702.113a-b: the awaken target only if its awaken cost (the
        // printed alternative cost) is paid.
        .filter(|t| !t.awaken || payment.alternative == Some(AlternativeCost::Printed))
        // Rule 601.2c: targets chosen only if it's cast under a condition
        // ("during your main phase").
        .filter(|t| t.chosen_as_cast(s, player, card))
        .collect();
    // Rule 702.47d: and what the cards spliced onto it target.
    let specs = crate::mechanics::splice::with_spliced_targets(&def, specs);
    // Rules 601.2b / 601.2c: X is announced before targets are chosen, so a
    // target restriction naming X ("target artifact with mana value X")
    // sees the announced value. Rules 601.2c / 702.33d: so does a number
    // of targets set by how many times it's kicked (announced in 601.2b).
    if let Some(obj) = s.object_mut(card) {
        obj.x = x;
        obj.costs_paid.times_kicked = crate::mechanics::kicker::times_kicked(payment);
        obj.costs_paid.repeatable = crate::mechanics::repeatable_cost::declared(payment);
    }
    // Rules 601.2a / 202.3e: the spell is on the stack by then, so its mana
    // value counts that X ("protection from mana value 3 or less").
    s.casting_targets = Some((card, targets.clone()));
    // Rule 601.2c: targets chosen at random are picked now.
    let picked =
        targets::pick_random_targets(s, &specs, &targets, player, Some(card), TargetedBy::Spell)?;
    let targets = targets_picked(s, player, picked).unwrap_or(targets);
    targets::validate_targets(s, &specs, &targets, player, Some(card), TargetedBy::Spell)?;
    s.casting_targets = None;
    let mut target_ctx = ResolutionContext::new(player, card);
    target_ctx.x = x;
    target_ctx.kicked = kicked;
    targets::check_target_set(s, &specs, &targets, &target_ctx)?;
    // Rule 601.2c: "you can't choose [something] as this spell's target as
    // you cast it" limits only the targets announced now.
    for (index, target) in targets.iter().enumerate() {
        if !s.allowed_as_cast_target(&def, target, player, card) {
            return Err(InvalidAction::IllegalTarget {
                index,
                target: *target,
            });
        }
    }
    targets::check_required_targets(s, &specs, &targets, card, Some(&def), &target_ctx)?;
    // Rules 118.8 / 118.8a / 601.2f: additional costs printed on the spell,
    // any number of them. Mana is part of the total cost (above).
    // The rest of a keyword's alternative cost (702.34a flashback, 702.185a
    // warp) and the costs of the permission it's cast with (601.3) too.
    let mut extra_costs: Vec<Cost> = def
        .abilities
        .iter()
        .filter_map(|a| match a {
            Ability::AdditionalCost(Cost::Mana(_))
            | Ability::OptionalAdditionalCost(Cost::Mana(_)) => None,
            Ability::AdditionalCost(c) => Some(c.clone()),
            // Rule 118.8b: an optional additional cost, when chosen.
            Ability::OptionalAdditionalCost(c) if optional_cost => Some(c.clone()),
            _ => None,
        })
        // The parts of a keyword's alternative cost and of the kicker costs
        // paid that aren't mana (702.34a, 702.33a).
        .chain(keyword_costs)
        .chain(from.permission_costs.iter().cloned())
        .chain(targeting_life_costs(s, player, &targets))
        .chain(costs_added_to_casting(s, &def, player, card))
        // Rules 107.3a / 601.2b / 601.2h: a cost naming X ("sacrifice an
        // artifact or creature with mana value X") is paid with the X
        // announced.
        .map(|mut c| {
            c.fix_x(x);
            c
        })
        .collect();
    // Rule 601.2f: an amount in a cost ("collect evidence X, where X is the
    // total mana value of the permanents this spell targets", "sacrifice
    // half the lands you control") is determined with the chosen targets,
    // and locked in.
    {
        let mut ctx = ResolutionContext::new(player, card);
        ctx.targets = targets.iter().map(|t| Some(*t)).collect();
        ctx.x = x;
        crate::engine::costs::lock_amounts(s, &mut extra_costs, &ctx);
    }
    if optional_cost
        && !def
            .abilities
            .iter()
            .any(|a| matches!(a, Ability::OptionalAdditionalCost(_)))
    {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-no-optional-cost",
                card = crate::i18n::Arg::name(&def.name)
            ),
        });
    }
    // Rules 118.8 / 118.9: a permanent named to return is for a cost that
    // asks for one: an alternative cost's (sneak, web-slinging:
    // `mechanics::declared_costs`) or another cost's ("Kicker—Return a
    // land you control", 702.33a).
    let names_return = payment
        .additional
        .iter()
        .any(|c| matches!(c, AdditionalCost::Return(_)));
    let alternative_returns = matches!(
        payment.alternative,
        Some(AlternativeCost::Sneak | AlternativeCost::WebSlinging | AlternativeCost::BeamMeUp)
    );
    if names_return
        && !alternative_returns
        && !extra_costs
            .iter()
            .any(|c| matches!(c, Cost::ReturnMatching { .. } | Cost::ReturnX(_)))
    {
        return Err(InvalidAction::CannotPayCost {
            reason: crate::i18n::msg!("errors-cost-no-return"),
        });
    }
    // Rule 118.3: a card named to put into a graveyard is for a cost that
    // asks for one.
    if payment
        .additional
        .iter()
        .any(|c| matches!(c, AdditionalCost::PutIntoGraveyard(_)))
        && !extra_costs
            .iter()
            .any(|c| matches!(c, Cost::PutIntoGraveyard { .. }))
    {
        return Err(InvalidAction::CannotPayCost {
            reason: crate::i18n::msg!("errors-cost-no-put-into-graveyard"),
        });
    }
    // Rule 118.3: only a cost that says so unattaches a permanent.
    if payment
        .additional
        .iter()
        .any(|c| matches!(c, AdditionalCost::Unattach(_)))
        && !extra_costs.iter().any(|c| matches!(c, Cost::Unattach(_)))
    {
        return Err(InvalidAction::CannotPayCost {
            reason: crate::i18n::msg!("errors-ability-cost-extras"),
        });
    }
    // Rules 118.9 / 119.4: life paid rather than the mana cost, equal to
    // the mana value (with the X chosen, 202.3e).
    let alternative_life = if payment.alternative == Some(AlternativeCost::LifeEqualToManaValue) {
        let x_count = def.mana_cost.as_ref().map_or(0, |c| c.x_count());
        let life = (def.mana_value() + x * x_count) as i32;
        if life > 0 && cant_pay_life(s, player, CostFor::SpellOrAbility) {
            return Err(InvalidAction::CannotPayCost {
                reason: crate::i18n::msg!("errors-need-life", life = life),
            });
        }
        life
    } else {
        0
    };
    let payer = CostPayer {
        player,
        source: card,
        payment,
        x,
        kind: AbilityPayKind::default(),
        paying: CostFor::SpellOrAbility,
        life_beside: phyrexian_life + alternative_life,
        targets: &targets,
    };
    payer.check(s, &extra_costs)?;
    // Rule 121.8: costs naming cards (a card to discard) were checked above,
    // before mana abilities run, so a card drawn while paying can't pay
    // them. Rules 601.2g-h: activate mana abilities, pay the total cost. Paying
    // the mana is the last step that can fail.
    // Rules 118.9 / 601.2h: "spend only mana produced by [sources] to cast
    // it this way".
    // Rules 106.6 / 601.2h: "spend only mana produced by [sources] to cast
    // this spell", however it's cast.
    let only_from = crate::ability::spend_only_mana_from(
        &as_cast,
        payment.alternative == Some(AlternativeCost::Printed),
    );
    // Rule 702.132a: before the caster activates mana abilities, another
    // player may pay for some of the generic mana; the caster then says how
    // they pay the rest.
    let assisted = crate::mechanics::assist::assisted(
        s,
        &crate::mechanics::assist::Casting {
            caster: player,
            spell: card,
            abilities: &as_cast,
            payment,
            cost: &cost,
            contains_x: cost_contains_x,
            only_from: only_from.as_ref(),
        },
    )?;
    let (helper, helped, cost, own_payment) = match assisted {
        Assisted::NotAsked => (player, vec![], cost, None),
        Assisted::Stopped => return Ok(()),
        Assisted::Paid {
            by,
            units,
            rest,
            payment,
        } => (by, units, rest, Some(payment)),
    };
    let payment = own_payment.as_deref().unwrap_or(payment);
    // Rule 601.2a: the spell is on the stack as its costs are paid; rule
    // 601.2g: mana abilities are activated before the costs are paid.
    zones::begin_to_pay_for(s, card);
    // Rule 700.17: choosing one or more modes for it (601.2b) is facing a
    // dilemma, before its costs are paid — by its caster, or under 700.2e by the opponent who chose.
    let dilemma = (mode.is_some() || !modes.is_empty())
        .then(|| def.spell_ability().map(|sp| sp.modes_chosen_by_opponent))
        .flatten()
        .map(|by_opponent| {
            if by_opponent {
                s.apnap_order()
                    .into_iter()
                    .find(|p| *p != player && s.player(*p).in_game())
                    .unwrap_or(player)
            } else {
                player
            }
        });
    if let Some(chooser) = dilemma {
        crate::mechanics::dilemma::face(s, chooser, card);
    }
    activate_mana_sources_on_stack(s, player, payment)?;
    tap_to_pay::check_named_objects(s, player, payment)?;
    crate::mechanics::declared_costs(s, player, card, &as_cast, payment, x)?;
    let pay = |s: &mut GameState, cost: &ManaCost| {
        pay_from_pool_from(
            s,
            player,
            cost,
            cost_contains_x,
            x,
            PaymentPurpose::Spell(card),
            payment.pool.as_deref(),
            only_from.as_ref(),
        )
    };
    let spent = match pay(s, &cost) {
        Ok(spent) => spent,
        // Rule 609.4b: "for one spell, you may spend mana as though it were
        // mana of any type to pay that spell's mana cost": used when the
        // mana couldn't pay otherwise.
        Err(e) => {
            let mana_cost = def.mana_cost.as_ref();
            let (Some(holder), Some(mana_cost), None) =
                (any_type_for_one(s, player), mana_cost, payment.alternative)
            else {
                return Err(e);
            };
            let spent = pay(s, &cost.any_type_for(mana_cost))?;
            zones::end_granted_player_abilities(s, holder);
            spent
        }
    };
    let crate::mana::ManaPaid {
        units: mut spent,
        on_x,
    } = spent;
    let own = spent.len();
    spent.extend(helped);
    // Rules 601.2h / 603.2c: paying each cost is its own event.
    history::new_group(s);
    let before_costs = s.history.this_turn.len();
    let since = before_costs;
    let sacrifice_bans = sacrifice_bans(s, CostFor::SpellOrAbility);
    // Rules 601.2h / 118.3: what the mana abilities used can't pay these (a
    // Treasure sacrificed for mana is gone).
    let mut sacrificed_for_cost = payer.pay(s, &extra_costs)?;
    // Rule 702.138a: the cards exiled for the escape cost.
    let exiled_to_escape = if payment.alternative == Some(AlternativeCost::Escape) {
        exiled_from_graveyards_since(s, since)
    } else {
        vec![]
    };
    history::new_group(s);
    sacrificed_for_cost.extend(crate::mechanics::pay_declared_costs(s, &declared));
    let discarded: Vec<ObjectId> = sacrificed_for_cost
        .iter()
        .copied()
        .filter(|id| {
            s.object(*id).is_some_and(|o| {
                payment
                    .additional
                    .iter()
                    .any(|c| matches!(c, AdditionalCost::Discard(card) if o.came_from(*card)))
            })
        })
        .collect();
    check_sacrifice_ban(s, player, since, &sacrifice_bans)?;
    // Rules 601.2h / 400.7d: the permanents sacrificed for them.
    let sacrificed: Vec<ObjectId> = s
        .history
        .this_turn
        .since(since)
        .iter()
        .filter_map(|e| match e {
            crate::event::GameEvent::Sacrificed { object, .. }
                if sacrificed_for_cost.contains(object) =>
            {
                s.object(*object).and_then(|o| o.former_id())
            }
            _ => None,
        })
        .collect();
    // Rules 702.51c / 702.126a / 701.67a / 702.66a: the convoking,
    // improvising and waterbending permanents tap, the delved cards are
    // exiled.
    let delved = tap_to_pay::tap_and_exile(s, payment);
    // Rule 701.67c: paying a waterbend cost is waterbending.
    if !waterbend.is_empty() {
        crate::mechanics::waterbend::waterbent(s, player);
    }
    crate::engine::damage::pay_life(s, player, phyrexian_life + alternative_life);
    // Rules 614.1a / 400.7h: "if that spell would be put into a graveyard,
    // exile it instead", from the effect that let it be cast.
    let exiled_instead = from.exiled_by_static
        || s.permissions_to_play(player, card)
            .any(|p| p.exiled_instead_of_graveyard);
    // "... put it on the bottom of its owner's library instead".
    let library_bottom_instead = s
        .permissions_to_play(player, card)
        .any(|p| p.library_bottom_instead_of_graveyard);
    // Rules 614.1c / 400.7h-i: "if you do, it enters tapped", for the
    // permanent the spell becomes.
    let enters_tapped = s
        .permissions_to_play(player, card)
        .any(|p| p.permanents_enter_tapped);
    let mut played = use_play_permission(
        s,
        player,
        card,
        from.by_static.as_ref(),
        from.permission_group,
        from.permanent_type,
    );
    // Rule 601.2i: the spell as it is cast, for looking back at the turn's
    // spells ("spells you've cast this turn").
    let mut cast_as = crate::event::LastKnown::new(def.clone(), player, def.is_token);
    if let Some(o) = s.object(card) {
        cast_as = cast_as.owned_by(o.owner).being_copy(o.is_copy);
    }
    let cast_as = std::sync::Arc::new(cast_as);

    // Rules 601.2h / 106.3: where the mana that paid it came from, judged
    // now (a Treasure sacrificed for it by its last known information).
    let spent_from = mana_spent_from(s, &spent);
    // Rule 307.5a: whether a sorcery couldn't have been cast now.
    let sorcery_couldnt = !sorcery_timing_ok(s, player);
    // Rule 601.2i: "if [condition] as you cast this spell", judged now;
    // "[amount] as you cast this spell", determined now and kept as the
    // condition "that amount is this number".
    let held_as_cast: Vec<crate::effect::Condition> =
        crate::effect::when_cast_parts(&def.abilities)
            .into_iter()
            .filter_map(|part| {
                let mut ctx = ResolutionContext::new(player, card);
                ctx.x = x;
                ctx.kicked = kicked;
                match part {
                    crate::effect::WhenCast::Condition(c) => {
                        condition_holds_with(s, &c, &ctx).then_some(c)
                    }
                    crate::effect::WhenCast::Amount(a) => {
                        let n = crate::engine::resolve::amount(s, &ctx, &a);
                        Some(crate::effect::Condition::AmountEquals { amount: a, n })
                    }
                }
            })
            .collect();
    // Rules 601.2a / 112.1: the card moves to the stack and becomes a spell.
    let from_zone = s.object(card).map(|o| o.zone).expect("card exists");
    let from_graveyard = matches!(from_zone, Zone::Graveyard(_));
    // Rules 601.2a / 603.2c: moving to the stack is its own event.
    history::new_group(s);
    let spell = zones::paid_for(s, card).expect("card exists");
    crate::visibility::became_spell(s, card, spell);
    // Rules 716.3b / 721.3b: an Adventure or Omen spell has only the inset
    // spell's characteristics.
    if let Some(faces) = &adventure {
        crate::mechanics::inset_spell::on_stack(s, faces);
    }
    // Rule 601.2i: what happens as it becomes cast (723.3c: casting the
    // copy of a prepare spell unprepares its permanent).
    crate::mechanics::became_cast(s, card);
    // Rule 611.2a: effects lasting "until this card is cast" end.
    zones::end_effects_where(s, |e| e.duration == crate::state::Duration::UntilCast(card));
    // Rules 611.3d / 400.7b: carried over to the permanent it becomes.
    grant_for_the_game(s, spell, std::mem::take(&mut played.grants));
    // Rules 611.2e / 400.7a: and is what the permission says, from now on.
    for changes in std::mem::take(&mut played.is) {
        for_the_game(
            s,
            spell,
            crate::state::ContinuousEffectKind::Characteristics(changes),
        );
    }
    if enters_tapped && let Some(o) = s.object_mut(spell) {
        o.played_enters_tapped = true;
    }
    // Rule 702.66a: the spell remembers the cards its delve exiled.
    if let Some(o) = s.object_mut(spell) {
        o.delved = delved;
        o.exiled_to_escape = exiled_to_escape;
    }
    // Rule 614.1a: "if that spell would be put into a graveyard, [exile it /
    // put it on the bottom of its owner's library] instead".
    for (rider, instead) in [
        (exiled_instead, Instead::Exile),
        (library_bottom_instead, Instead::PutOnBottomOfLibrary),
    ] {
        if rider {
            let rule = StaticAbility::Replace {
                event: ProposedEvent::PutIntoGraveyard {
                    what: ObjectFilter::them(),
                },
                instead,
            };
            zones::rule_about(s, player, rule, spell, crate::state::Duration::Permanent);
        }
    }
    if let Some(obj) = s.object_mut(spell) {
        obj.controller = player;
        obj.cast = true;
        obj.cast_when_sorcery_couldnt = sorcery_couldnt;
        obj.held_as_cast = held_as_cast;
        obj.cast_from_hand = from.from_hand;
        obj.cast_from_graveyard = from_graveyard;
        obj.cast_from_zone = Some(from_zone);
        obj.cast_by_its_permission = from.by_its_permission;
        // Rule 601.2a: who cast it.
        obj.cast_by = Some(player);
        // Rule 118.9: the alternative cost paid, if any.
        obj.alternative_cost_paid = payment.alternative;
        obj.x = x;
        // Rule 118.8b: whether its optional additional cost was paid.
        obj.costs_paid.optional_additional = optional_cost;
        // Rules 118.8 / 601.2b: and which option of a cost with several.
        obj.costs_paid.option = one_of_named(payment).first().copied();
        // Rules 107.4f / 702.150a: the Phyrexian symbols paid with life (a
        // {B} paid with life isn't one).
        obj.costs_paid.phyrexian_life = phyrexian_symbols;
        // Rules 702.33c-d: how many times it was kicked.
        obj.costs_paid.times_kicked = crate::mechanics::kicker::times_kicked(payment);
        obj.costs_paid.repeatable = crate::mechanics::repeatable_cost::declared(payment);
        // Rule 702.27a: its buyback cost was paid.
        obj.costs_paid.buyback = crate::mechanics::buyback::declared(payment);
        // Rules 118.8 / 601.2b: the mana paid for counters, by whom offered.
        obj.costs_paid.mana_for_counters = payment
            .additional
            .iter()
            .filter_map(|c| match c {
                AdditionalCost::ManaForCounters { source, amount } => Some((*source, *amount)),
                _ => None,
            })
            .collect();
        // Rules 601.2b / 118.8: the object chosen for its cost (or beheld
        // for it, 701.4a: "the creature you chose or the card you
        // revealed"), and the creature type chosen with it.
        obj.costs_paid.chosen = payment.additional.iter().find_map(|c| match c {
            AdditionalCost::Choose(id) | AdditionalCost::Behold(id) => Some(*id),
            _ => None,
        });
        // Rule 702.51c: the creatures tapped for convoke "convoked" it.
        obj.costs_paid.convoked = tap_to_pay::Named::of(payment).convoke;
        if chosen_type.is_some() {
            obj.chosen_creature_type = chosen_type;
        }
        // Rule 601.2h: the mana that paid its total cost.
        obj.mana_spent_to_cast = spent.iter().map(|u| u.kind).collect();
        // Rule 107.4h: the {S} among it.
        obj.mana_spent_snow = spent.iter().filter(|u| u.snow).map(|u| u.kind).collect();
        obj.mana_spent_sources = spent_from;
        obj.helped_by = (own < spent.len()).then_some(helper);
        // Rule 601.2h: "the amount of {B} spent on X".
        obj.mana_spent_on_x = on_x;
        // Rules 601.2b / 400.7j: the cards discarded to pay for it.
        obj.costs_paid.discarded = discarded;
        obj.costs_paid.sacrificed = sacrificed;
    }
    // Rule 603.7g: "if you cast it any time a sorcery couldn't have been
    // cast, ..." creates a delayed triggered ability now, if it's by the
    // ability that says so that it was cast then.
    if by_own_flash {
        let delayed: Vec<(crate::state::DelayedAt, Effect)> = def
            .abilities
            .iter()
            .filter_map(|a| match a {
                Ability::Static(StaticAbility::DelayedIfCastWithoutSorceryTiming {
                    at,
                    effect,
                }) => Some((at.clone(), (**effect).clone())),
                _ => None,
            })
            .collect();
        for (at, effect) in delayed {
            let source_name = s.name_of(spell);
            s.delayed_triggers.push(crate::state::DelayedTrigger {
                outer_roles: crate::state::Roles::about(Target::Object(spell)),
                source_found: None,
                key: None,
                origin: s.resolving_origin(),
                source_transformations: None,
                controller: player,
                source: spell,
                source_name,
                at,
                targets: vec![Target::Object(spell)],
                effect,
                this_turn: false,
                x: 0,
                target_specs: vec![],
                created_turn: s.turn.number,
            });
        }
    }
    // Rule 106.6: what the mana spent on this spell does to it.
    apply_mana_riders(s, player, &spent[..own], spell);
    apply_mana_riders(s, helper, &spent[own..], spell);
    // Rule 610.5: statics that give spells their controller casts an
    // ability, as each is cast; 611.2f: "the next spell you cast this turn"
    // effects begin to apply to it now (601.2a).
    // Judged by the spell on the stack, which knows how it was cast ("spells
    // you cast from your hand", rule 601.2a).
    for ability in granted_to_cast_spell(s, spell, player) {
        let with = crate::mechanics::offspring::granted_with(s, spell, &ability);
        crate::engine::resolve::grant_until_end_of_turn(s, spell, ability);
        if let Some(with) = with {
            crate::engine::resolve::grant_until_end_of_turn(s, spell, with);
        }
    }
    let as_spell = s.characteristics_arc(spell).unwrap_or_else(|| def.clone());
    let next: Vec<usize> = s
        .next_spell_effects
        .iter()
        .enumerate()
        .filter(|(_, (p, f, _))| {
            *p == player
                && targets::matches_as_cast(
                    s,
                    f,
                    &as_spell,
                    player,
                    card,
                    from_zone,
                    Asker::new(player, None),
                )
        })
        .map(|(i, _)| i)
        .collect();
    // Rule 611.2f: every matching effect applies to this spell and is used
    // up.
    for &i in next.iter().rev() {
        let (_, _, ability) = s.next_spell_effects.remove(i);
        // Rule 118.9: "can be cast without paying its mana cost" applied as
        // it was cast (`may_cast_without_paying`), and rule 601.3 "as though
        // it had flash" as casting began; they're used up either way and
        // give the spell nothing to keep.
        if !next_spell_permission(&ability) {
            crate::engine::resolve::grant_until_end_of_turn(s, spell, ability);
        }
    }
    // Rule 601.2i: what paying the declared optional costs does.
    crate::mechanics::declared_costs_cast(s, spell, &declared);
    // Rule 702.33f: the spell (and the permanent it becomes) remembers
    // which kicker costs were paid.
    if let Some(obj) = s.object_mut(spell) {
        obj.kicked = kicked > 0;
        obj.kicked_with = kicked;
    }
    s.stack.push(StackEntry {
        source_transformations: None,
        source_found: None,
        granted_by: None,
        text: None,
        created_by: None,
        trigger_batch: None,
        controller: player,
        source: StackSource::Spell(spell),
        target_specs: specs,
        targets: targets.clone(),
        extra_targets: vec![],
        roles: Default::default(),
        x,
        kicked,
        mode,
        modes,
        event_amount: 0,
        event_excess: 0,
        event_mana: vec![],
        votes: vec![],
        event_counters: vec![],
        // Rule 702.133a: jump-start's exile, like flashback's.
        flashback: flashback || from.exiled_leaving_stack,
        sacrificed_for_cost,
        ability_index: None,
        ability_identity: None,
        ability_id: None,
        triggered: false,
        loyalty: false,
        mana_spent: vec![],
        mana_spent_snow: vec![],
        mana_spent_sources: vec![],
        cant_be_copied: false,
        backup: false,
        triggering_targets: None,
        durations_begun: Vec::new(),
    });
    // Rule 601.2i: abilities that trigger on a spell being cast trigger now,
    // including "becomes the target of" triggers such as ward (702.21a).
    // Rules 601.2c / 601.2h: its targets were chosen before its costs were
    // paid.
    let left = history::departed_since(s, before_costs);
    triggers::fire_became_targets(s, &targets, spell, player, false, &left);
    triggers::fire_targets_chosen(s, &targets, spell, player, None, &left);
    triggers::fire_put_on_stack(s, spell);
    triggers::fire(
        s,
        crate::event::GameEvent::SpellCast {
            spell,
            caster: player,
            cast: cast_as,
            from: from_zone,
            alternative: payment.alternative,
            allowed_by,
            permitted_by: from.by_static.as_ref().and_then(|p| p.source),
            // Rules 601.2h / 700.14: the mana spent to pay its total cost.
            mana_spent: spent.len() as u32,
        },
    );
    // Rule 611.2a: effects lasting "until a player casts [such a spell]" end.
    let ended: Vec<bool> = s
        .continuous_effects
        .iter()
        .map(|e| match &e.duration {
            crate::state::Duration::UntilASpellIsCast {
                spells,
                controller,
                source,
            } => crate::engine::targets::object_matches(
                s,
                spells,
                spell,
                Asker::new(*controller, Some(*source)),
            ),
            _ => false,
        })
        .collect();
    let ended: Vec<u64> = s
        .continuous_effects
        .iter()
        .zip(ended)
        .filter_map(|(e, ends)| ends.then_some(e.timestamp))
        .collect();
    zones::end_effects_where(s, |e| ended.contains(&e.timestamp));
    // Rule 700.13: casting a spell that targets an opponent or what they
    // control is a crime.
    crate::mechanics::crime::commit(s, player, spell, &targets);
    s.log(if kicked > 0 {
        msg!(
            "log-casts-kicked",
            player = s.player_arg(player),
            card = s.name_arg(spell),
            id = spell.to_string()
        )
    } else {
        msg!(
            "log-casts",
            player = s.player_arg(player),
            card = s.name_arg(spell),
            id = spell.to_string()
        )
    });
    // Rule 601.2i: the spell becomes cast; the caster receives priority
    // (117.3c, in `engine::after_action`). Rule 117.7: it will resolve
    // before what was below it.
    Ok(())
}

/// Rules 601.2c / 602.2b: the targets picked at random, if they were, for the
/// spell or ability `player` is putting on the stack, recorded as chosen that
/// way (`GameEvent::ChoseAtRandom`).
fn targets_picked(
    s: &mut GameState,
    player: PlayerId,
    picked: Option<Vec<Target>>,
) -> Option<Vec<Target>> {
    if picked.as_ref().is_some_and(|p| !p.is_empty()) {
        let what = crate::event::RandomChoice::Targets;
        crate::engine::resolve::chose_at_random(s, player, what);
    }
    picked
}
