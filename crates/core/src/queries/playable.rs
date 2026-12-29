//! What a player can play right now, from any zone, in one call: the land
//! cards they may play (rules 305.1-305.3: from their hand, or from
//! another zone an effect lets them play it from, with a land play left,
//! in their main phase with an empty stack, or as an effect resolves) and
//! the cards they may cast ([`can_cast`](super::can_cast)), each with the
//! action that does it; and how many land plays they have left this turn
//! (305.2, 305.2a).
//!
//! Lands are tried with `apply` (`PlayLand`), spells with `cast_action`,
//! so whatever is listed is accepted.

use crate::ApplyFlags;
use crate::action::GameAction;
use crate::i18n::{Arg, tr};
use crate::ids::{ObjectId, PlayerId};
use crate::state::GameState;
use crate::zone::Zone;
use serde::{Deserialize, Serialize};

/// How a card listed by [`playable_cards`] is played (rule 701.18b:
/// playing a card is playing it as a land or casting it).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub enum PlayKind {
    /// Played as a land (rule 305.1): `GameAction::PlayLand`.
    Land,
    /// Cast as a spell (rule 601.2): `GameAction::CastSpell`.
    Spell,
}

/// One card the player can play now.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PlayableCard {
    /// The card; for a card outside the game (`outside`), the object it
    /// becomes as it's brought in to be played, not yet in the state.
    pub object: ObjectId,
    /// The zone it's played from (`Outside`: from outside the game, rule
    /// 400.11b).
    pub zone: Zone,
    /// Rule 400.11b: a card the player owns outside the game, at this
    /// index of their `sideboard`; the action names it so
    /// (`CardToPlay::Outside`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outside: Option<usize>,
    pub kind: PlayKind,
    /// A modal double-faced card cast by its back face (rule 712.8b;
    /// `can_cast` with `back_face`) or played as a land by its back face
    /// (712.9; `PlayLand` with `back_face`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub back_face: bool,
    /// A spell cast transformed, its back face up: from the graveyard with
    /// disturb (rule 702.146a; `disturb_action`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub transformed: bool,
    /// What to show on the button: "Play Forest", "Cast Lightning Bolt".
    pub label: String,
    /// An action `apply` accepts that plays it (a spell: with the first
    /// legal targets, costs and mana found, as `cast_action` gives it; a
    /// client asking for choices builds its own from `cast_info`).
    pub action: GameAction,
    /// Rule 601.3: a land several effects let the player play: the one it's
    /// played by is their choice. `None` when there's nothing to choose; a
    /// spell's are in `CastInfo::permissions`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permissions: Option<LandPermissions>,
}

/// The effects that each let the player play a land, for them to choose the
/// one they play it by (rule 601.3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct LandPermissions {
    /// "Choose the effect that lets you play it".
    pub prompt: String,
    pub options: Vec<LandPermission>,
}

/// One effect that lets the player play a land.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct LandPermission {
    /// The object whose ability or effect it is (`PlayLand.permission`).
    pub source: ObjectId,
    /// The choice in words: that object's name.
    pub label: String,
    /// The action that plays the land by it.
    pub action: GameAction,
}

/// Rules 305.2 / 305.2a: the land plays the player has this turn.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct LandPlays {
    /// Lands played this turn (rule 305.2: any zone, any effect).
    pub played: u32,
    /// Lands the player may play this turn: one, plus one for each
    /// additional land play an effect gives (305.2a); `None` when any
    /// number may be.
    pub allowed: Option<u32>,
    /// Of those, how many are left; `None` when any number may be played.
    pub remaining: Option<u32>,
    /// In words: "1 land play left this turn", "No land plays left this
    /// turn", "Any number of land plays this turn".
    pub label: String,
}

/// What [`playable_cards`] answers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PlayableCards {
    /// The cards the player can play now, lands and spells, in zone
    /// order: their hand, the hands they can see, graveyards, exile, the
    /// command zone, tops of libraries, then their cards outside the game
    /// (rule 400.11b).
    pub cards: Vec<PlayableCard>,
    pub land_plays: LandPlays,
}

/// Every card `player` can play right now, lands and spells, from any zone,
/// with the action that plays it, and their land plays this turn.
pub fn playable_cards(state: &GameState, player: PlayerId) -> PlayableCards {
    let mut cards = vec![];
    for (id, zone) in candidates(state, player) {
        // A land card may also be cast, as its Adventure (rule 716.3d) or
        // face down (708.4).
        cards.extend(playable_land(state, player, id, zone));
        cards.extend(castable(state, player, id, zone));
    }
    cards.extend(from_outside(state, player, true));
    PlayableCards {
        cards,
        land_plays: land_plays(state, player),
    }
}

/// The land cards `player` can play right now, from any zone (the lands
/// of [`playable_cards`], without trying any spell), and their land plays
/// this turn.
pub fn playable_lands(state: &GameState, player: PlayerId) -> PlayableCards {
    PlayableCards {
        cards: candidates(state, player)
            .into_iter()
            .flat_map(|(id, zone)| playable_land(state, player, id, zone))
            .chain(from_outside(state, player, false))
            .collect(),
        land_plays: land_plays(state, player),
    }
}

/// Rules 305.2 / 305.2a: the lands `player` has played this turn, may
/// play, and has left.
pub fn land_plays(state: &GameState, player: PlayerId) -> LandPlays {
    let played = state.lands_played_this_turn(player);
    let allowed = Some(state.lands_allowed_per_turn(player)).filter(|n| *n != u32::MAX);
    let remaining = allowed.map(|a| a.saturating_sub(played));
    let label = match remaining {
        None => tr!("play-land-plays-any"),
        Some(n) => tr!("play-land-plays-left", count = n),
    };
    LandPlays {
        played,
        allowed,
        remaining,
        label,
    }
}

/// The cards a player could play from anywhere, or use there in another way,
/// with their zones: their hand, what they can see of the others' hands,
/// every graveyard, exile, the command zone and the top card of each library
/// (rules 305.1, 601.3: zones but their hand need an effect allowing it, which
/// `apply` checks).
pub fn candidates(state: &GameState, player: PlayerId) -> Vec<(ObjectId, Zone)> {
    let mut out: Vec<ObjectId> = state.player(player).hand.clone();
    for p in state.players.iter().filter(|p| p.id != player) {
        out.extend(p.hand.iter().filter(|id| state.visible_to(**id, player)));
    }
    for p in &state.players {
        out.extend(p.graveyard.iter().copied());
    }
    out.extend(state.exile.iter().copied());
    out.extend(state.command.iter().copied());
    for p in &state.players {
        out.extend(p.library.first().copied());
    }
    out.into_iter()
        .filter_map(|id| state.object(id).map(|o| (id, o.zone)))
        .collect()
}

/// Rule 400.11b: the cards `player` owns outside the game that they can
/// play now (an effect lets them), each tried as it's brought in to be
/// played (`super::brought_in`), the actions naming it by its sideboard
/// index; with `spells`, cast ones too, else only lands.
fn from_outside(state: &GameState, player: PlayerId, spells: bool) -> Vec<PlayableCard> {
    let mut out = vec![];
    for index in 0..state.outside_to_choose(player).len() {
        let Some((staged, id)) = super::brought_in(state, player, index) else {
            continue;
        };
        let zone = Zone::Outside(player);
        let mut found = playable_land(&staged, player, id, zone);
        if spells {
            found.extend(castable(&staged, player, id, zone));
        }
        out.extend(found.into_iter().map(|c| PlayableCard {
            outside: Some(index),
            action: super::naming_outside(c.action, id, index),
            permissions: c.permissions.map(|p| {
                LandPermissions {
                    options: p
                        .options
                        .into_iter()
                        .map(|o| LandPermission {
                            action: super::naming_outside(o.action, id, index),
                            ..o
                        })
                        .collect(),
                    ..p
                }
            }),
            ..c
        }));
    }
    out
}

/// Rules 305.1-305.3: `PlayLand` for the card, if `apply` accepts it; rule
/// 712.9: for a modal double-faced card, by each of its faces that's a
/// land ("Play [that face]").
pub(super) fn playable_land(
    state: &GameState,
    player: PlayerId,
    id: ObjectId,
    zone: Zone,
) -> Vec<PlayableCard> {
    let Some(obj) = state.object(id) else {
        return vec![];
    };
    let back_name = crate::mechanics::double_faced::back_face_is_land(&obj.card)
        .then(|| obj.card.turned_over().map(|c| c.name.clone()))
        .flatten();
    let mut out = vec![];
    for back_face in [false, true] {
        let name = match (back_face, &back_name) {
            (false, _) if obj.card.is_land() => super::object_name(state, id),
            (true, Some(name)) => Arg::name(name),
            _ => continue,
        };
        let playing = |source: Option<ObjectId>| {
            let action = GameAction::play_land(player, id)
                .back_face(back_face)
                .permission(source)
                .build();
            crate::apply(state, action.clone(), &ApplyFlags::NONE)
                .is_ok()
                .then_some(action)
        };
        let Some(action) = playing(None) else {
            continue;
        };
        let options: Vec<LandPermission> = super::permissions_to_name(state, player, id, back_face)
            .into_iter()
            .filter_map(|source| {
                Some(LandPermission {
                    source,
                    label: super::view::object_name(state, source),
                    action: playing(Some(source))?,
                })
            })
            .collect();
        out.push(PlayableCard {
            object: id,
            zone,
            outside: None,
            kind: PlayKind::Land,
            back_face,
            transformed: false,
            label: tr!("play-land", card = name),
            action,
            permissions: (options.len() > 1).then(|| LandPermissions {
                prompt: tr!("cast-choose-permission"),
                options,
            }),
        });
    }
    out
}

/// The ways `player` can cast the card now (`cast_action`): normally (or
/// as its Adventure or a half), and as a modal double-faced card's back
/// face.
pub(super) fn castable(
    state: &GameState,
    player: PlayerId,
    id: ObjectId,
    zone: Zone,
) -> Vec<PlayableCard> {
    let Some(obj) = state.object(id) else {
        return vec![];
    };
    let back = obj.card.is_modal_double_faced() && !obj.card.is_back_face();
    let back_name = obj.card.turned_over().map(|c| c.name.clone());
    let mut out = vec![];
    for back_face in [false, true] {
        if back_face && !back {
            continue;
        }
        let Some(action) = super::cast_action(state, id, back_face, None) else {
            continue;
        };
        if action.player() != player {
            continue;
        }
        // Cast only for its disturb, overload, cleave, bestow or mutate cost:
        // offered below, with the words for it.
        if let GameAction::CastSpell { payment, .. } = &action
            && matches!(
                payment.alternative,
                Some(
                    crate::action::AlternativeCost::Disturb
                        | crate::action::AlternativeCost::MoreThanMeetsTheEye
                        | crate::action::AlternativeCost::Overload
                        | crate::action::AlternativeCost::Cleave
                        | crate::action::AlternativeCost::Bestow
                        | crate::action::AlternativeCost::Mutate
                )
            )
        {
            continue;
        }
        let name = match (&back_name, back_face) {
            (Some(name), true) => Arg::name(name),
            _ => super::object_name(state, id),
        };
        out.push(PlayableCard {
            object: id,
            zone,
            outside: None,
            kind: PlayKind::Spell,
            back_face,
            transformed: false,
            label: tr!("play-cast", card = name.clone()),
            action,
            permissions: None,
        });
    }
    // Rule 702.148a: a card with cleave, for its cleave cost.
    if obj.card.cleave().is_some()
        && let Some(action) = super::cleave_action(state, id)
        && action.player() == player
    {
        out.push(PlayableCard {
            object: id,
            zone,
            outside: None,
            kind: PlayKind::Spell,
            back_face: false,
            transformed: false,
            label: tr!("play-cast-cleave", card = super::object_name(state, id)),
            action,
            permissions: None,
        });
    }
    // Rule 702.96a: a card with overload, for its overload cost.
    if obj
        .card
        .text_changed_version(crate::action::AlternativeCost::Overload)
        .is_some()
        && let Some(action) = super::overload_action(state, id)
        && action.player() == player
    {
        out.push(PlayableCard {
            object: id,
            zone,
            outside: None,
            kind: PlayKind::Spell,
            back_face: false,
            transformed: false,
            label: tr!("play-cast-overload", card = super::object_name(state, id)),
            action,
            permissions: None,
        });
    }
    // Rule 702.102a: a split card with fuse, both halves fused.
    if obj.card.has_printed_keyword(crate::ability::Keyword::Fuse)
        && let Some(action) = super::fused_action(state, id)
        && action.player() == player
    {
        out.push(PlayableCard {
            object: id,
            zone,
            outside: None,
            kind: PlayKind::Spell,
            back_face: false,
            transformed: false,
            label: tr!("play-cast-fused", card = super::object_name(state, id)),
            action,
            permissions: None,
        });
    }
    // Rule 702.103a: a card with bestow, cast bestowed.
    if crate::mechanics::bestow::cost(&state.abilities_as_cast(id, player)).is_ok()
        && let Some(action) = super::bestow_action(state, id)
        && action.player() == player
    {
        out.push(PlayableCard {
            object: id,
            zone,
            outside: None,
            kind: PlayKind::Spell,
            back_face: false,
            transformed: false,
            label: tr!("play-cast-bestow", card = super::object_name(state, id)),
            action,
            permissions: None,
        });
    }
    // Rule 702.140a: a card with mutate, for its mutate cost.
    if crate::mechanics::mutate::cost(&state.abilities_as_cast(id, player)).is_ok()
        && let Some(action) = super::mutate_action(state, id)
        && action.player() == player
    {
        out.push(PlayableCard {
            object: id,
            zone,
            outside: None,
            kind: PlayKind::Spell,
            back_face: false,
            transformed: false,
            label: tr!("play-cast-mutate", card = super::object_name(state, id)),
            action,
            permissions: None,
        });
    }
    // Rule 702.146a: a card with disturb, transformed from the graveyard.
    let has_disturb = obj
        .card
        .abilities
        .iter()
        .any(|a| matches!(a, crate::ability::Ability::Disturb(_)));
    if has_disturb
        && matches!(zone, Zone::Graveyard(_))
        && let (Some(name), Some(action)) = (&back_name, super::disturb_action(state, id))
        && action.player() == player
    {
        out.push(PlayableCard {
            object: id,
            zone,
            outside: None,
            kind: PlayKind::Spell,
            back_face: false,
            transformed: true,
            label: tr!("play-cast-disturb", card = Arg::name(name)),
            action,
            permissions: None,
        });
    }
    // Rule 702.162a: a card with More Than Meets the Eye, converted.
    if crate::mechanics::more_than_meets_the_eye::cost(&obj.card).is_ok()
        && let (Some(name), Some(action)) = (&back_name, super::converted_action(state, id))
        && action.player() == player
    {
        out.push(PlayableCard {
            object: id,
            zone,
            outside: None,
            kind: PlayKind::Spell,
            back_face: false,
            transformed: true,
            label: tr!("play-cast-converted", card = Arg::name(name)),
            action,
            permissions: None,
        });
    }
    out
}
