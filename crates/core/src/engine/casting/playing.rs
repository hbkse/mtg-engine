//! Playing lands, and the permissions that let cards be played (rules 116.2a, 305).

use super::{cant_play_from_hand, own_permission, sorcery_timing_ok};
use crate::ability::{Ability, StaticAbility};
use crate::action::Payment;
use crate::engine::asker::Asker;
use crate::engine::resolve::condition_holds;
use crate::engine::{triggers, zones};
use crate::error::InvalidAction;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::state::{GameState, StaticPlay};
use crate::zone::Zone;

/// Rules 305.1-305.3 / 101.2: whether nothing stops `player` from playing
/// the land `card` (with the face up it's played by) but where it is and
/// what else is going on: an effect that has them play it as it resolves
/// answers for those.
pub(crate) fn may_play_land_now(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
) -> Result<(), InvalidAction> {
    let zone = s
        .object(card)
        .ok_or(InvalidAction::NoSuchObject(card))?
        .zone;
    // Rule 305.3: never on another player's turn.
    if s.turn.active_player != player {
        return Err(InvalidAction::SorceryTiming);
    }
    // Rules 305.1 / 101.2: "you can't play lands" wins over any permission.
    for src in s.static_sources() {
        for st in s.active_statics(src).iter() {
            if let StaticAbility::CantPlayLands {
                players,
                from,
                lands,
            } = st
                && GameState::who_ok(*players, player, src.controller)
                && from.is_none_or(|z| crate::engine::targets::zone_ok(z, zone))
                && lands.as_ref().is_none_or(|f| {
                    crate::engine::targets::object_matches(
                        s,
                        f,
                        card,
                        Asker::new(src.controller, Some(src.id)),
                    )
                })
            {
                return Err(InvalidAction::InvalidChoice {
                    reason: crate::i18n::msg!(
                        "errors-cant-play-lands",
                        source = crate::error::object_name(s, src.id)
                    ),
                });
            }
        }
    }
    // Rules 305.1 / 101.2: "you can't play cards from your hand".
    if zone == Zone::Hand(player) && cant_play_from_hand(s, player) {
        return Err(InvalidAction::WrongZone { object: card });
    }
    // Rules 305.2 / 305.2a / 305.3: one land per turn, plus extra lands
    // allowed by effects; 305.2b: never beyond that, whatever zone or
    // effect the land is played from.
    if s.lands_played_this_turn(player) >= s.lands_allowed_per_turn(player) {
        return Err(InvalidAction::LandLimitReached);
    }
    Ok(())
}

/// Rules 701.18 / 701.18a: to play a land is to put it onto the
/// battlefield from where it is; 701.18b: playing a card is playing it as a
/// land or casting it (`PlayPermission`, `StaticAbility::MayPlay`).
pub(crate) fn play_land(
    s: &mut GameState,
    player: PlayerId,
    card: ObjectId,
    back_face: bool,
) -> Result<(), InvalidAction> {
    // Rule 712.9: the player chose to play a modal double-faced card's
    // back face; only that face is judged from here on (it must be a land,
    // and permissions are judged by it), and the card enters with it up.
    // (Refused, the turn is undone with the rest of the action.)
    if back_face {
        crate::mechanics::double_faced::play_back_face(s, card)?;
    }
    let obj = s.object(card).ok_or(InvalidAction::NoSuchObject(card))?;
    let zone = obj.zone;
    // Rules 305.1 / 712.9: the face played must be a land.
    if !obj.card.is_land() {
        return Err(InvalidAction::NotALand { object: card });
    }
    // Rule 305.1: from your hand, or from elsewhere if an effect allows it
    // (601.3: a permission with a condition only while it holds).
    let permission = play_permissions(s, player, card)
        .filter(|p| !p.cast_only)
        .min_by_key(|p| p.group.is_some());
    let (permitted, group) = (permission.is_some(), permission.and_then(|p| p.group));
    // A static "you may play [cards] from [zone]" that isn't cast-only.
    // (An unlimited one is used before one allowed once each turn.)
    let by_static = s
        .static_play_permissions(player, card)
        .into_iter()
        .filter(|p| !p.cast_only)
        .min_by_key(|p| p.once_each_turn);
    // Rule 601.3: the player may have named which of them they play it by
    // (the card itself, for its own keyword); it has to be one.
    let named = s.named_permission(card);
    // A keyword letting it be played from here (mayhem, 702.187c).
    let by_keyword =
        named.is_none_or(|n| n == card) && crate::mechanics::land_play_permission(s, player, obj);
    let by_rule = zone == Zone::Hand(player) && named.is_none();
    if !by_rule && !permitted && by_static.is_none() && !by_keyword {
        return Err(not_permitted_by(s, card, named));
    }
    if !sorcery_timing_ok(s, player) {
        return Err(InvalidAction::SorceryTiming);
    }
    may_play_land_now(s, player, card)?;
    s.log(msg!(
        "log-plays",
        player = s.player_arg(player),
        card = s.name_arg(card)
    ));
    // Rule 400.7i: "each land played this way enters tapped" applies to
    // the permanent the card becomes, as a replacement effect on its
    // entering (614.1c, applied with the others in `zones`).
    if s.permissions_to_play(player, card)
        .any(|p| p.lands_enter_tapped || p.permanents_enter_tapped)
        && let Some(o) = s.object_mut(card)
    {
        o.played_enters_tapped = true;
    }
    // Rule 601.3 (for lands, 305.1): a static permission is used only when
    // it's what allows playing the land from here.
    let by_static = by_static.filter(|_| !by_rule && !permitted && !by_keyword);
    // Rule 601.3 (Muldrotha): a land played this way is the land.
    let land_type = by_static
        .as_ref()
        .and_then(|p| p.permanent_types.first().copied());
    let permitted_by = by_static.as_ref().and_then(|p| p.source);
    let mut played = use_play_permission(s, player, card, by_static.as_ref(), group, land_type);
    played.land_enters_as(s, card);
    // Rule 305.9: playing a land doesn't use the stack.
    let land = zones::play_land_onto_battlefield(s, card, player);
    if let Some(land) = land {
        grant_for_the_game(s, land, played.grants);
    }
    // Rule 305.2: it counts toward the lands played this turn.
    let land = land.unwrap_or(card);
    triggers::fire(
        s,
        crate::event::GameEvent::LandPlayed {
            player,
            land,
            from: zone,
            permitted_by,
        },
    );
    Ok(())
}

/// Rule 601.3: the objects whose abilities or effects each let `player` play
/// `card` from where it is, in the order they came to, for the player to
/// name one (`GameState::playing_by`): the card itself for its own ability
/// or keyword. Of those that ask and give nothing beyond playing it, only
/// the first is there: which of them is used makes no difference.
pub(crate) fn permission_sources(s: &GameState, player: PlayerId, card: ObjectId) -> Vec<ObjectId> {
    let _layers = s.layer_session();
    let Some(obj) = s.object(card) else {
        return vec![];
    };
    let land = obj.card.is_land();
    let mut found: Vec<(ObjectId, bool)> = vec![];
    let own = if land {
        crate::mechanics::land_play_permission(s, player, obj)
    } else {
        crate::mechanics::cast_permission(s, player, obj, &Payment::default())
            .is_ok_and(|m| m.is_some())
            || own_permission(s, player, obj).is_some()
    };
    if own {
        found.push((card, false));
    }
    for p in s.static_play_permissions(player, card) {
        if let Some(source) = p.source
            && !(land && p.cast_only)
        {
            found.push((source, p.has_no_terms() && !uses_matter(s, source)));
        }
    }
    for p in play_permissions(s, player, card) {
        if let Some(source) = p.source
            && !(land && p.cast_only)
        {
            found.push((source, p.has_no_terms()));
        }
    }
    let mut out: Vec<ObjectId> = vec![];
    let mut plain = None;
    for (source, no_terms) in found {
        if out.contains(&source) || (no_terms && plain.is_some()) {
            continue;
        }
        if no_terms {
            plain = Some(source);
        }
        out.push(source);
    }
    out
}

/// Whether playing a card by the permission of `source` gives the card
/// something, or triggers an ability of `source`'s (rules 611.3d, 603.2).
fn uses_matter(s: &GameState, source: ObjectId) -> bool {
    s.ability_list(source).iter().any(|a| match a {
        Ability::Static(
            StaticAbility::GrantToPlayedThisWay(_) | StaticAbility::PlayedThisWayIs(_),
        ) => true,
        Ability::Triggered(t) => t.trigger.is_own_permission_used(),
        _ => false,
    })
}

/// Rule 601.3: why `card` can't be played from where it is: nothing lets it
/// be, or not the permission its player named.
pub(super) fn not_permitted_by(
    s: &GameState,
    card: ObjectId,
    named: Option<ObjectId>,
) -> InvalidAction {
    match named {
        None => InvalidAction::WrongZone { object: card },
        Some(source) => InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-not-permitted-by",
                source = crate::error::object_name(s, source),
                card = crate::error::object_name(s, card)
            ),
        },
    }
}

/// Rules 601.3 / 305.1: the effects letting `player` play `card` from the
/// zone it's in now (a permission with a condition, "you may play it if
/// you control a Kavu", only while the condition holds). Several effects
/// may each allow it ("you may play that card this turn. You may cast
/// Equipment spells this way without paying their mana costs"): the
/// player plays it by whichever they choose.
pub(super) fn play_permissions(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
) -> impl Iterator<Item = &crate::state::PlayPermission> {
    s.permissions_to_play(player, card).filter(move |p| {
        p.has_begun(s)
            && p.condition
                .as_ref()
                .is_none_or(|c| condition_holds(s, c, player, p.source, false))
    })
}

/// Rule 601.3 / 305.1: a card played from another zone used up the effect
/// that allowed it: a one-shot play permission is spent, and a static
/// ability's "a permanent spell of each permanent type" records the type.
pub(super) fn use_play_permission(
    s: &mut GameState,
    player: PlayerId,
    card: ObjectId,
    by_static: Option<&StaticPlay>,
    group: Option<u64>,
    permanent_type: Option<crate::card::CardType>,
) -> PlayedThisWay {
    // Rule 601.3: a permission to play N cards among several (`group`, when
    // it's the one used) has one use fewer for the others; the Nth uses it
    // up for all of them.
    s.play_permissions
        .retain(|p| !(p.player == player && p.card == card));
    for p in &mut s.play_permissions {
        if p.group.is_some() && p.group == group {
            p.group_plays = p.group_plays.saturating_sub(1);
            // "For each nonland card type, you may cast a spell of that
            // type": the type it was cast as is used.
            p.one_of_each_type.retain(|t| Some(*t) != permanent_type);
        }
    }
    s.play_permissions
        .retain(|p| p.group.is_none() || p.group_plays > 0);
    // Rule 601.3: the permanent type it was played as is used up for the
    // permission's source this turn.
    if let (Some(t), Some(src)) = (permanent_type, by_static.and_then(|p| p.source))
        && let Some(o) = s.object_mut(src)
    {
        o.permanent_types_played_this_turn.push(t);
    }
    // Rules 611.3d / 400.7b: what the permission's source gives the card.
    let mut played = PlayedThisWay::default();
    let Some(src) = by_static.and_then(|p| p.source) else {
        return played;
    };
    // Rule 601.3: "once each turn" is used up; an unlimited permission of
    // the same permanent leaves it unused.
    if by_static.is_some_and(|p| p.once_each_turn)
        && let Some(o) = s.object_mut(src)
    {
        o.permission_used_this_turn = true;
    }
    if let Some(o) = s.object(src) {
        for st in s.active_statics(o) {
            match st {
                StaticAbility::GrantToPlayedThisWay(a) => played.grants.push(*a),
                // Rule 611.2e: what it is.
                StaticAbility::PlayedThisWayIs(changes) => played.is.push(changes),
                _ => {}
            }
        }
    }
    // Rule 601.3: a permission an effect gave the player to play one card
    // ("you may play a card you own from outside the game this turn")
    // ends as it's used.
    if let Some(given) = by_static
        .filter(|p| p.once_each_turn)
        .and_then(|p| p.given_by)
    {
        zones::end_effects_where(s, |e| e.timestamp == given);
    }
    played
}

/// What the effect that let a card be played gives it: abilities for the
/// rest of the game (rules 611.3d, 400.7b) and characteristic changes (611.2e).
#[derive(Default)]
pub(super) struct PlayedThisWay {
    pub(super) grants: Vec<Ability>,
    pub(super) is: Vec<crate::effect::CharacteristicChanges>,
}

impl PlayedThisWay {
    /// Rule 611.2e: the changes wait for the land `card` becomes to enter the
    /// battlefield (`GameState::entering_with`).
    fn land_enters_as(&mut self, s: &mut GameState, card: ObjectId) {
        for changes in self.is.drain(..) {
            s.entering_with.push((card, changes));
        }
    }
}

/// Rules 611.3d / 400.7b: `object` (a spell or the permanent a land became)
/// gains these abilities for the rest of the game.
pub(crate) fn grant_for_the_game(s: &mut GameState, object: ObjectId, abilities: Vec<Ability>) {
    for a in abilities {
        let gains = crate::state::ContinuousEffectKind::GainAbility(Box::new(a));
        for_the_game(s, object, gains);
    }
}

/// Rule 611.2a: a continuous effect on `object` with no duration.
pub(super) fn for_the_game(
    s: &mut GameState,
    object: ObjectId,
    kind: crate::state::ContinuousEffectKind,
) {
    let timestamp = s.next_timestamp;
    s.next_timestamp += 1;
    let origin = s.resolving_origin();
    s.continuous_effects.push(crate::state::ContinuousEffect {
        origin,
        kind,
        affected: vec![object],
        duration: crate::state::Duration::Permanent,
        timestamp,
        key: None,
    });
}
