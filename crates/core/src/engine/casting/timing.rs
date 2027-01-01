//! When and from where a spell may be cast (rules 117.1a, 601.3, 702.8).

use super::{
    abilities_as_cast, allowed_alternative_cost, being_cast, cast_from, play_permissions,
    with_declared_costs,
};
use crate::ability::{Ability, Cost, Keyword, StaticAbility};
use crate::action::{AdditionalCost, AlternativeCost, Payment};
use crate::card::{CardDefinition, CardType};
use crate::engine::asker::Asker;
use crate::engine::resolve::{condition_holds, condition_holds_with};
use crate::engine::targets;
use crate::error::InvalidAction;
use crate::ids::{ObjectId, PlayerId};
use crate::object::GameObject;
use crate::stack::StackSource;
use crate::state::{GameState, ResolutionContext, StaticPlay};
use crate::target::{ObjectFilter, Target};
use crate::zone::Zone;

/// Rules 116.2a / 305.1 / 505.6a-b / 117.1a: sorcery-speed timing: the
/// active player, a main phase, an empty stack. Rule 307.5: "only as a
/// sorcery" means just this, whether or not the player could cast a
/// sorcery (304.5: "as an instant" needs only priority, which `apply`
/// already checks).
pub(crate) fn sorcery_timing_ok(s: &GameState, player: PlayerId) -> bool {
    s.turn.active_player == player && s.turn.step.is_main() && s.stack.is_empty()
}

/// Rules 702.61a-b: while a spell with split second is on the stack,
/// players can't cast spells or activate abilities that aren't mana
/// abilities (mana abilities and special actions stay available); 702.61c:
/// more instances change nothing.
pub(super) fn split_second_check(s: &GameState) -> Result<(), InvalidAction> {
    let locked = s.stack.iter().any(|e| match e.source {
        StackSource::Spell(id) => s.has_keyword(id, crate::ability::Keyword::SplitSecond),
        _ => false,
    });
    if locked {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-split-second"),
        });
    }
    Ok(())
}

/// Why a card may be cast from where it is (rule 601.3).
pub(super) struct CastFrom {
    pub(super) from_hand: bool,
    /// An effect's permission (`GameState::play_permissions`) is what lets it
    /// be cast; its terms apply only then.
    pub(super) by_permission: bool,
    /// That permission's group (`PlayPermission::group`).
    pub(super) permission_group: Option<u64>,
    /// A static ability allowing it ("you may cast ... from ...").
    pub(super) by_static: Option<StaticPlay>,
    /// Rules 601.3 / 118.8: additional costs the way it's cast asks for
    /// ("you may cast this card from your graveyard by discarding a card in
    /// addition to paying its other costs", or a static permission's).
    pub(super) permission_costs: Vec<Cost>,
    /// The static ability letting it be cast says "if a spell cast this way
    /// would be put into a graveyard, exile it instead" (614.1a).
    pub(super) exiled_by_static: bool,
    /// The keyword it's cast with exiles it whenever it would leave the
    /// stack (jump-start, 702.133a).
    pub(super) exiled_leaving_stack: bool,
    /// Rule 601.3: the type it's cast as, by a "permanent spell of each
    /// permanent type" permission (`by_static`) or a resolved effect's "for
    /// each nonland card type, ... a spell of that type".
    pub(super) permanent_type: Option<crate::card::CardType>,
    /// The card's own ability is what lets it be cast
    /// (`GameObject::cast_by_its_permission`).
    pub(super) by_its_permission: bool,
}

/// Rules 118.9 / 601.3: whether a static ability lets `player` cast
/// `card` (with characteristics `def`, being cast from `zone`) without
/// paying its mana cost, without itself letting it be cast from that zone
/// (`StaticAbility::CastWithoutPayingManaCost`), or "the next [filter]
/// spell you cast this turn" gets that ability as it's cast (611.2f,
/// `Effect::NextSpellThisTurn`). The spell is judged as proposed (601.3b).
pub(crate) fn may_cast_without_paying(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
    def: &CardDefinition,
    zone: Zone,
) -> bool {
    let free = |st: &StaticAbility| matches!(st, StaticAbility::CastWithoutPayingManaCost { .. });
    if s.next_spell_effects.is_empty() && !s.could_have_static(free) {
        return false;
    }
    let _layers = s.layer_session();
    let as_cast = |f: &ObjectFilter, chooser: PlayerId, source: Option<ObjectId>| {
        targets::matches_as_cast(s, f, def, player, card, zone, Asker::new(chooser, source))
    };
    let by_static = s.static_sources().any(|src| {
        s.active_statics(src).iter().any(|st| {
            matches!(&st, StaticAbility::CastWithoutPayingManaCost { spells, casters, .. }
                if GameState::who_ok(*casters, player, src.controller)
                    && as_cast(spells, src.controller, Some(src.id)))
        })
    });
    // Rule 611.2f: each matching "next spell" effect applies to this spell.
    let next = s
        .next_spell_effects
        .iter()
        .filter(|(p, f, _)| *p == player && as_cast(f, player, None))
        .any(|(_, _, a)| {
            matches!(a, Ability::Static(StaticAbility::CastWithoutPayingManaCost { spells, .. })
                if as_cast(spells, player, None))
        });
    by_static || next
}

/// Rules 601.3 / 113.6f: the card's own ability lets `player` cast it from
/// the zone it's in ("you may cast this card from your graveyard [by
/// [costs] in addition to paying its other costs]", "from exile", "if
/// [condition]"): the costs it asks for (118.8). The card's abilities as
/// they are now (613.1f: an effect may have given it the ability, "creature
/// cards in your graveyard gain 'You may cast this card from your
/// graveyard'"); from exile only face up.
pub(super) fn own_permission(
    s: &GameState,
    player: PlayerId,
    obj: &GameObject,
) -> Option<Vec<Cost>> {
    use crate::target::FilterZone;
    let zone = match obj.zone {
        Zone::Graveyard(_) if s.in_graveyard_to_play_from(player, obj.zone) => {
            FilterZone::Graveyard
        }
        Zone::Exile if obj.owner == player && !obj.face_down && !obj.turned_up_to_play => {
            FilterZone::Exile
        }
        Zone::Command if obj.owner == player => FilterZone::Command,
        _ => return None,
    };
    s.ability_list(obj.id).iter().find_map(|a| match a {
        Ability::MayCastThisFrom(z) if *z == zone => Some(vec![]),
        _ if zone != FilterZone::Graveyard => None,
        Ability::CastFromGraveyardWithCosts(costs) => Some(costs.clone()),
        // "You may cast this card from your graveyard if [condition]".
        Ability::CastFromGraveyardIf(condition)
            if condition_holds(s, condition, player, Some(obj.id), false) =>
        {
            Some(vec![])
        }
        _ => None,
    })
}

/// For `how_far`: whether `card` (`def` as proposed) may be cast from where
/// it is for the cost `payment` names, `refused` being why `cast_from` won't
/// have it now: also at another time (a plotted card outside a main phase,
/// 702.170d), or if the condition of what lets it were met.
pub(super) fn lets_it_be_cast(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
    def: &CardDefinition,
    payment: &Payment,
    refused: Option<&InvalidAction>,
) -> bool {
    let another_time = match refused {
        None | Some(InvalidAction::SorceryTiming) => true,
        Some(InvalidAction::WrongZone { .. }) if payment.alternative.is_none() => {
            let on_its_own = s.object(card).is_some_and(|o| {
                s.in_graveyard_to_play_from(player, o.zone)
                    && s.ability_list(card)
                        .iter()
                        .any(|a| matches!(a, Ability::CastFromGraveyardIf(_)))
            });
            on_its_own
                || s.permissions_to_play(player, card)
                    .any(|p| p.has_begun(s) && p.condition.is_some() && !p.free)
        }
        Some(_) => false,
    };
    // Rule 118.9: the keyword whose cost it is, on this card.
    another_time
        && match payment.alternative {
            None
            | Some(
                AlternativeCost::WithoutPayingManaCost
                | AlternativeCost::LifeEqualToManaValue
                | AlternativeCost::WaterbendManaValue,
            ) => true,
            Some(alternative) => crate::mechanics::alternative_cost(
                s,
                player,
                card,
                &abilities_as_cast(s, def, card, player),
                def,
                alternative,
                None,
            )
            .is_ok(),
        }
}

/// Rule 101.2: `player` has "you can't play cards from your hand"
/// (`StaticAbility::CantPlayFromHand`).
pub(super) fn cant_play_from_hand(s: &GameState, player: PlayerId) -> bool {
    s.player_has(player, |st| matches!(st, StaticAbility::CantPlayFromHand))
}

/// Rules 601.3 / 118.9: whether `player` may cast `card` from the zone
/// it's in now for `alternative` (an alternative cost applies wherever the
/// card may be cast, and some let it be cast from elsewhere: 702.34a
/// flashback, 702.138a escape), or for its mana cost with `None`: only
/// where it is, not whether its costs can be paid; what casting it refuses
/// as the wrong zone.
pub(crate) fn may_cast_from_its_zone(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
    alternative: Option<AlternativeCost>,
) -> bool {
    let payment = Payment {
        alternative,
        ..Payment::default()
    };
    !matches!(
        cast_from(s, player, card, 0, &payment, None),
        Err(InvalidAction::WrongZone { .. })
    )
}

/// Rule 601.2b: whether casting `def` asks for "a creature type" as part of
/// its cost, its optional additional cost paid or not.
pub(crate) fn asks_creature_type(def: &CardDefinition, optional_cost: bool) -> bool {
    def.abilities.iter().any(|a| match a {
        Ability::AdditionalCost(Cost::ChooseCreatureType) => true,
        Ability::OptionalAdditionalCost(Cost::ChooseCreatureType) => optional_cost,
        _ => false,
    })
}

/// Rules 702.62a / 702.62c: whether `player` could begin to cast `card`
/// by putting it onto the stack from their hand now: its type and flash
/// decide when, effects that stop it being cast count, and whether the
/// casting could be completed (its costs, 118.6; its targets) doesn't.
pub(crate) fn could_begin_to_cast_from_hand(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
) -> Result<(), InvalidAction> {
    let obj = s.object(card).ok_or(InvalidAction::NoSuchObject(card))?;
    if obj.zone != Zone::Hand(player) {
        return Err(InvalidAction::WrongZone { object: card });
    }
    let def = obj.copiable_values();
    // Rule 305.9: a land isn't cast.
    if def.is_land() {
        return Err(InvalidAction::CannotCastLand { object: card });
    }
    if cant_play_from_hand(s, player) {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-cant-be-cast",
                card = crate::i18n::Arg::name(&def.name)
            ),
        });
    }
    check_may_begin_casting(s, player, card, &def, 0, &Payment::default(), &[], false)
}

/// "You may cast this spell as though it had flash."
pub(super) fn is_own_flash(ability: &Ability) -> bool {
    matches!(ability, Ability::Static(StaticAbility::CastAsThoughFlash { spells })
        if spells.is_itself())
}

/// Rules 601.3 / 603.7g: whether `card`, which `player` may begin to cast
/// (`check_may_begin_casting`), is cast by its own "you may cast this spell
/// as though it had flash": the player says so (`AdditionalCost::OwnFlash`),
/// or nothing else lets it be cast now.
#[allow(clippy::too_many_arguments)]
pub(super) fn cast_by_own_flash(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
    def: &CardDefinition,
    x: u32,
    payment: &Payment,
    targets: &[Target],
    during_resolution: bool,
) -> bool {
    if during_resolution || !def.abilities.iter().any(is_own_flash) {
        return false;
    }
    crate::lookups::step_now(s, |now| now.is_main());
    if sorcery_timing_ok(s, player) {
        return false;
    }
    payment.additional.contains(&AdditionalCost::OwnFlash) || {
        let mut without = def.clone();
        without.abilities.retain(|a| !is_own_flash(a));
        check_may_begin_casting(s, player, card, &without, x, payment, targets, false).is_err()
    }
}

/// Rules 601.3 / 603.7g: whether `player`, casting `card` now, chooses
/// between its own "you may cast this spell as though it had flash" and
/// another effect that allows it, and it matters which
/// (`AdditionalCost::OwnFlash`).
pub(crate) fn may_choose_own_flash(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
    def: &CardDefinition,
) -> bool {
    let payment = Payment::default();
    def.abilities.iter().any(|a| {
        matches!(
            a,
            Ability::Static(StaticAbility::DelayedIfCastWithoutSorceryTiming { .. })
        )
    }) && def.abilities.iter().any(is_own_flash)
        && !sorcery_timing_ok(s, player)
        && check_may_begin_casting(s, player, card, def, 0, &payment, &[], false).is_ok()
        && !cast_by_own_flash(s, player, card, def, 0, &payment, &[], false)
}

/// Rule 601.3d: "you may cast this spell as though it had flash if it
/// targets [a permanent you control]": whether `player`, casting `card`
/// now (`def` as proposed, with X = `x` and what `payment` declares), may
/// only with targets that meet such a condition, and `targets` don't.
pub(crate) fn needs_targets_for_flash(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
    def: &CardDefinition,
    x: u32,
    payment: &Payment,
    targets: &[Target],
) -> bool {
    def.abilities
        .iter()
        .any(|a| matches!(a, Ability::FlashIf(condition) if targets::refers_to_targets(condition)))
        && check_may_begin_casting(s, player, card, def, x, payment, targets, false)
            == Err(InvalidAction::SorceryTiming)
}

/// Rules 601.2a-b / 601.3: whether `player` may begin to cast `card` now
/// (`def` as proposed, with X = `x`, the `targets` proposed and the choices
/// `payment` declares):
/// split second (702.61a), effects forbidding it (101.2, 601.3), the
/// legendary sorcery rule (205.4e) and timing (117.1a, 307.1), unless it's
/// cast while an effect resolves (608.2g). Nothing about its costs.
#[allow(clippy::too_many_arguments)]
pub(super) fn check_may_begin_casting(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
    def: &CardDefinition,
    x: u32,
    payment: &Payment,
    targets: &[Target],
    during_resolution: bool,
) -> Result<(), InvalidAction> {
    // Rules 601.3a-b: the spell as proposed, with the choices made for it
    // (its mana value counts the X chosen, 202.3e).
    let as_proposed = |filter: &ObjectFilter, chooser: PlayerId, source: Option<ObjectId>| {
        let from = s.object(card).map_or(Zone::Stack, |o| o.zone);
        let by = Asker::new(chooser, source).proposing(card, x);
        targets::matches_as_cast(s, filter, def, player, card, from, by)
    };
    // Rule 702.61a: no other spell while a spell with split second is on
    // the stack.
    split_second_check(s)?;
    // Rule 601.3: an effect may forbid casting it.
    if s.cant_be_cast(card) {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-cant-be-cast",
                card = crate::i18n::Arg::name(&def.name)
            ),
        });
    }
    // Rule 205.4e: a legendary instant or sorcery can be cast only by a
    // player who controls a legendary creature or planeswalker.
    if def.is_legendary()
        && (def.has_type(CardType::Instant) || def.has_type(CardType::Sorcery))
        && !s.permanents().any(|o| {
            o.controller == player
                && s.characteristics_arc(o.id).is_some_and(|c| {
                    c.is_legendary() && (c.is_creature() || c.has_type(CardType::Planeswalker))
                })
        })
    {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-legendary-sorcery"),
        });
    }
    // Rules 601.3 / 117.1a: instants (304.1) and flash (702.8a) may be cast
    // any time you have priority, everything else at sorcery speed
    // (302.1, 307.1, 505.6a). 601.3c: paying a flash surcharge lets it
    // begin as though it had flash; 601.6a: whether it may is decided as
    // casting begins, whatever paying its costs changes.
    // Rule 113.6e: the card's own abilities that modify how it can be cast
    // (flash, "as though it had flash if you pay ...") work from where it's
    // cast.
    let instant_speed = def.has_type(CardType::Instant)
        || def.has_printed_keyword(Keyword::Flash)
        // Rule 113.6e: "you may cast this spell as though it had flash"
        // works from the zone it's cast from.
        || def.abilities.iter().any(is_own_flash)
        // Rules 601.3d-e: flash that an effect gives it, as the spell it
        // would be ("creature cards you own that aren't on the battlefield
        // have flash").
        || crate::layers::as_spell(s, def, player, card).has_printed_keyword(Keyword::Flash)
        || s.static_sources().any(|src| {
            s.active_statics(src).iter().any(|st| {
                matches!(st, StaticAbility::CastAsThoughFlash { spells }
                    if (src.controller == player || spells.is_for_any_player())
                        // Rule 601.3b: judged as the spell it would be, a
                        // card with bestow as the Aura it's cast as.
                        && as_proposed(spells, player, Some(src.id)))
            })
        })
        || (payment.additional.contains(&AdditionalCost::FlashSurcharge)
            && def
                .abilities
                .iter()
                .any(|a| matches!(a, Ability::FlashIfPaying(_))))
        // Rules 611.2f / 601.3: "the next [filter] spell you cast this turn
        // can be cast as though it had flash", judged as it's proposed.
        || s.next_spell_effects.iter().any(|(p, f, a)| {
            *p == player
                && as_proposed(f, player, None)
                && matches!(a, Ability::Static(StaticAbility::CastAsThoughFlash { spells })
                    if as_proposed(spells, player, None))
        })
        // Rule 601.3: "if you cast a spell this way, you may cast it as
        // though it had flash": by that permission, on its terms.
        || {
            let paying = |a| payment.alternative == Some(a);
            let life = paying(AlternativeCost::LifeEqualToManaValue);
            let needs_free = paying(AlternativeCost::WithoutPayingManaCost)
                && s.object(card)
                    .is_some_and(|o| !may_cast_without_paying(s, player, card, &o.card, o.zone))
                && !play_permissions(s, player, card).any(|p| p.free);
            s.static_play_permissions_as_proposed(player, card, Some(x))
                .iter()
                .any(|p| {
                    p.as_though_flash && p.life_for_mana_value == life && (p.free || !needs_free)
                })
        }
        // Rule 702.48a: a permanent sacrificed for its offering.
        || crate::mechanics::offering::gives_flash(&def.abilities, payment)
        // Rule 601.3: an alternative cost that allows casting it now
        // (sneak, 702.190a).
        || crate::mechanics::alternative_cost_timing(s, player, payment)
        // Rule 601.3c: "without paying their mana costs and as though they
        // had flash": only when cast without paying its mana cost, by the
        // permission's own alternative cost (118.9), judged as proposed
        // (601.3b).
        || (payment.alternative == Some(AlternativeCost::WithoutPayingManaCost)
            && s.static_sources().any(|src| {
                s.active_statics(src).iter().any(|st| {
                    matches!(st, StaticAbility::CastWithoutPayingManaCost {
                        spells,
                        casters,
                        as_though_flash: true,
                    } if GameState::who_ok(*casters, player, src.controller)
                        && being_cast(s, spells, def, player, card, src.controller, Some(src.id)))
                })
            }))
        // Rule 601.3c: an alternative cost a static ability allows, "if you
        // cast a spell this way, you may cast it as though it had flash".
        || (payment.alternative == Some(AlternativeCost::Allowed)
            && allowed_alternative_cost(s, player, card, payment)
                .is_ok_and(|allowed| allowed.as_though_flash))
        // Rule 601.3d: "as though it had flash if [condition]", and "this
        // spell has flash as long as [condition]", judged with the value
        // chosen for X and the targets proposed ("if it targets ..."). Rule 601.3c: "if you [pay an additional cost]":
        // judged with the optional costs the payment declares (118.8b;
        // teamwork, 702.194b) as paid. Rules 601.3d / 118.9: "without paying its mana
        // cost and as though it had flash" (`FlashIf(AlternativeCostPaid)`)
        // is judged with the alternative cost the payment declares (601.2b)
        // as the one paid.
        || def.abilities.iter().any(|a| match a {
            Ability::FlashIf(condition) => Some(condition),
            a => a.flash_on_the_stack_if(),
        }.is_some_and(|condition| {
            {
                let mut ctx = ResolutionContext::new(player, card);
                ctx.x = x;
                ctx.targets = targets.iter().map(|t| Some(*t)).collect();
                with_declared_costs(s, card, payment, |s| condition_holds_with(s, condition, &ctx))
            }
        }));
    if !instant_speed && !during_resolution && !sorcery_timing_ok(s, player) {
        return Err(InvalidAction::SorceryTiming);
    }
    // Rules 307.1 / 101.2: "can cast spells only any time they could cast a
    // sorcery" wins over flash.
    if !during_resolution
        && !sorcery_timing_ok(s, player)
        && s.player_has(player, |st| matches!(st, StaticAbility::CastOnlyAsSorcery))
    {
        return Err(InvalidAction::SorceryTiming);
    }
    // Rules 101.2 / 601.3 / 601.3a: a spell a player can't cast, judged as
    // it would be on the stack with the choices made while proposing it.
    for src in s.static_sources() {
        for st in s.active_statics(src).iter() {
            // Rule 613.10: "enchanted creature's controller can't cast
            // [spells]" gives that player the ability, being its "you".
            let (st, you) = match st {
                StaticAbility::ForPlayers { players, ability } => {
                    let by = Asker::new(src.controller, Some(src.id));
                    if !targets::player_is(s, *players, player, by) {
                        continue;
                    }
                    (&**ability, player)
                }
                st => (st, src.controller),
            };
            if let StaticAbility::CantCast { spells, casters } = st
                && GameState::who_ok(*casters, player, you)
                && as_proposed(spells, src.controller, Some(src.id))
            {
                return Err(InvalidAction::InvalidChoice {
                    reason: crate::i18n::msg!(
                        "errors-cant-be-cast-because",
                        card = crate::i18n::Arg::name(&def.name),
                        source = crate::error::object_name(s, src.id)
                    ),
                });
            }
        }
    }
    Ok(())
}
