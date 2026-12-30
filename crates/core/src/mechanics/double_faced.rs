//! Double-faced cards (rule 712) and transforming (rule 701.27).
//!
//! How it's built: a card's definition is its front face, which carries
//! its back face in `CardDefinition::double_faced` (built with
//! `with_back_face` for a transforming card, 712.2, or
//! `with_modal_back_face` for a modal one, 712.3); each face carries the
//! other, so either can be the one that's up. A game object's `card` is
//! the face that's up, and all the engine reads is that face:
//! - 712.6 / 712.6c / 712.6e: each face has its own characteristics, and a
//!   double-faced permanent or spell has only those of the face that's up;
//!   712.6d / 202.3b: the back face of a transforming card has its front
//!   face's mana value (`CardDefinition::mana_value`).
//! - 712.6a / 712.11: anywhere but the battlefield and the stack the card
//!   has its front face up, and it enters the battlefield from anywhere
//!   but the stack front face up (`front_face`, applied on every zone
//!   change by `zones::move_object`); 712.8 / 712.6b: it's cast front
//!   face up, with only its front face's characteristics on the stack,
//!   unless 712.8b lets its caster choose the back face of a modal card
//!   (`cast_back_face`, from `GameAction::CastSpell::back_face`); 712.8c:
//!   only that face is evaluated to see whether it can be cast; 712.10:
//!   a resolving spell enters with the face it had on the stack.
//! - 712.9: a player playing a modal double-faced card as a land chooses
//!   a face that's a land (`GameAction::PlayLand::back_face`,
//!   `play_back_face`, turned over before anything is judged, so only that
//!   face is, and a permission to play lands judges it), and it enters with
//!   that face up; a "play lands from among them" or "play that card"
//!   effect offers that face (`has_land_face`, `back_face_is_land`).
//! - 712.11a: "put onto the battlefield transformed" turns the card over
//!   as it moves (`put_onto_battlefield_transformed`); a card that isn't
//!   double-faced stays where it is.
//! - 701.27a / 701.27c / 712.15: transforming turns a permanent over to its other
//!   face; it stays the same object, so every effect on it keeps applying
//!   (`transform`). 701.27d / 712.7: a permanent that isn't a
//!   double-faced card doesn't transform; 701.27e / 701.28e: nor into an
//!   instant or sorcery face. 701.27g: an ability of the permanent
//!   transforms it only if it hasn't transformed since the ability was put
//!   on the stack (or, for a delayed trigger, created).
//! - 701.27f: "whenever this transforms into [this face]" triggers on
//!   `GameEvent::Transformed` (`Trigger::transforms_into_this`).
//! - 701.27i: an "as this transforms into [this face]" ability the
//!   permanent has once turned over is applied while it transforms, before
//!   those triggers (`StaticAbility::AsTransformsInto`,
//!   `Ability::as_transforms_into`); entering transformed isn't
//!   transforming (712.11a), so it isn't applied then.
//! - 707.8: a copy of a double-faced permanent copies the face that's up
//!   and isn't double-faced itself (`CardDefinition::face_copy`); 707.8a:
//!   a token copy is a double-faced token, entering with the same face up
//!   (the whole card is copied); 707.10g: likewise a copy of a spell.
//! - 712.16: a card name chosen may be either face's name
//!   (`registry::card_name`).
//! - 704.5j: the legend rule compares the names of the faces that are up.

use crate::ability::{Ability, StaticAbility, Trigger};
use crate::card::{CardDefinition, CardType, DoubleFaced, DoubleFacedKind};
use crate::effect::{Amount, Effect, Objects, PlayerRef};
use crate::engine::{triggers, zones};
use crate::error::InvalidAction;
use crate::event::{EventFilter, EventKind, GameEvent};
use crate::i18n::{Arg, msg};
use crate::ids::{ObjectId, PlayerId};
use crate::object::CounterKind;
use crate::state::GameState;
use crate::target::ObjectFilter;
use std::sync::Arc;

impl CardDefinition {
    /// Rule 712.2: a transforming (nonmodal) double-faced card, `self` its
    /// front face and `back` its back face. Rule 712.6d: the back face has
    /// no mana cost of its own (its colors come from its color indicator,
    /// 204.2).
    pub fn with_back_face(self, mut back: CardDefinition) -> Self {
        back.mana_cost = None;
        self.with_other_face(DoubleFacedKind::Transforming, back)
    }

    /// Rule 712.3: a modal double-faced card, `self` its front face and
    /// `back` its back face, each with its own mana cost; either may be
    /// cast (712.8b).
    pub fn with_modal_back_face(self, back: CardDefinition) -> Self {
        self.with_other_face(DoubleFacedKind::Modal, back)
    }

    fn with_other_face(mut self, kind: DoubleFacedKind, mut back: CardDefinition) -> Self {
        // It's one card: both faces have its identity.
        back.oracle_id = self.oracle_id.clone();
        back.double_faced = None;
        self.double_faced = Some(Box::new(DoubleFaced {
            kind,
            back: false,
            other_face: back,
        }));
        self
    }

    /// Rule 712.1: this is a face of a double-faced card.
    pub fn is_double_faced(&self) -> bool {
        self.double_faced.is_some()
    }

    /// Rules 712.2b / 712.3b: this is the back face of a double-faced card.
    pub fn is_back_face(&self) -> bool {
        self.double_faced.as_ref().is_some_and(|d| d.back)
    }

    /// Rule 712.3: a face of a modal double-faced card.
    pub fn is_modal_double_faced(&self) -> bool {
        self.double_faced
            .as_ref()
            .is_some_and(|d| d.kind == DoubleFacedKind::Modal)
    }

    /// The front face's characteristics, whichever face this is.
    pub fn front_face_definition(&self) -> &CardDefinition {
        match &self.double_faced {
            Some(d) if d.back => &d.other_face,
            _ => self,
        }
    }

    /// The back face's characteristics, whichever face this is; `None`
    /// for a card that isn't double-faced.
    pub fn back_face_definition(&self) -> Option<&CardDefinition> {
        match &self.double_faced {
            Some(d) if d.back => Some(self),
            Some(d) => Some(&d.other_face),
            None => None,
        }
    }

    /// Rule 701.27a: the card turned over, its other face up; `None` for a
    /// card that isn't double-faced (701.27d).
    pub fn turned_over(&self) -> Option<CardDefinition> {
        let dfc = self.double_faced.as_ref()?;
        let mut up = self.clone();
        up.double_faced = None;
        // The printing goes with the face that's up; the other face has
        // none (as the registry's card has none on its back face), so a
        // card turned over twice is the card it was.
        up.printing = None;
        let mut other = dfc.other_face.clone();
        // Which printing it is doesn't change (display only), nor whether
        // it's a token (rule 111.1), which goes with the face that's up too.
        other.printing = self.printing.clone();
        up.is_token = other.is_token;
        other.is_token = self.is_token;
        other.double_faced = Some(Box::new(DoubleFaced {
            kind: dfc.kind,
            back: !dfc.back,
            other_face: up,
        }));
        Some(other)
    }

    /// Rule 707.8: what a copy of this face copies: the face's copiable
    /// values alone, not a double-faced card (so a copy of a transforming
    /// card's back face has mana value 0, 712.6d).
    pub fn face_copy(&self) -> CardDefinition {
        let mut c = self.clone();
        c.double_faced = None;
        c
    }
}

impl Ability {
    /// "As this permanent transforms into [this face], [effect]" (rule
    /// 701.27i), printed on the face it transforms into.
    pub fn as_transforms_into(effect: Effect) -> Ability {
        Ability::Static(StaticAbility::AsTransformsInto {
            effect: Box::new(effect),
        })
    }
}

impl Effect {
    /// Rules 712.11a / 122.6a: "put [these cards] onto the battlefield
    /// transformed under [player]'s control [with N kind counters on it]".
    pub fn put_onto_battlefield_transformed(
        what: Objects,
        under: PlayerRef,
        counters: Option<(CounterKind, Amount)>,
    ) -> Effect {
        Effect::PutOntoBattlefieldTransformedUnder {
            what,
            under,
            counters,
            tapped: false,
            attached_to: None,
        }
    }

    /// "... attached to [player]" (rules 303.4f, 702.5d), on
    /// `put_onto_battlefield_transformed` or `create_tokens`
    /// (`Effect::attached_to` for an object).
    pub fn attached_to_player(mut self, to: PlayerRef) -> Effect {
        match &mut self {
            Effect::PutOntoBattlefieldTransformedUnder { attached_to, .. }
            | Effect::CreateTokens { attached_to, .. } => {
                *attached_to = Some(crate::effect::EntersAttachedTo::Player(to))
            }
            other => panic!("attached_to_player on {other:?}"),
        }
        self
    }
}

impl Trigger {
    /// "Whenever this [permanent] transforms into [this face]" (rule
    /// 701.27f: it triggers if the permanent transformed and is this face
    /// right after, which it is exactly when the ability, printed on this
    /// face, exists). The permanent is the extra object.
    pub fn transforms_into_this() -> Trigger {
        Trigger::On(EventFilter::new(EventKind::Transformed).object(ObjectFilter::attached_self()))
    }
}

/// Rules 712.6a / 712.11: `card` as it is anywhere but the battlefield and
/// the stack: front face up.
pub(crate) fn front_face(card: Arc<CardDefinition>) -> Arc<CardDefinition> {
    if card.is_back_face() {
        card.turned_over().map(Arc::new).unwrap_or(card)
    } else {
        card
    }
}

/// Rule 712.8b: `player` casts the back face of the modal double-faced
/// card `card`: it's turned over before anything about the spell is
/// checked, since only the face that will be up on the stack is evaluated
/// (712.8c), and it goes to the stack that way.
pub(crate) fn cast_back_face(s: &mut GameState, card: ObjectId) -> Result<(), InvalidAction> {
    // Rule 712.8a: only an effect lets a transforming card be cast
    // transformed; no card here has one.
    s.object(card).ok_or(InvalidAction::NoSuchObject(card))?;
    modal_back_face_up(s, card).map_err(|name| InvalidAction::InvalidChoice {
        reason: crate::i18n::msg!("errors-no-back-face", card = crate::i18n::Arg::name(&name)),
    })
}

/// Rule 712.9: `player` plays the back face of the modal double-faced
/// card `card` as a land: it's turned over before anything about playing
/// it is checked (that face must be a land, and an effect letting lands be
/// played from its zone judges that face), and it enters the battlefield
/// with that face up (`zones::move_object` keeps the face of a card
/// entering from anywhere but the battlefield).
pub(crate) fn play_back_face(s: &mut GameState, card: ObjectId) -> Result<(), InvalidAction> {
    s.object(card).ok_or(InvalidAction::NoSuchObject(card))?;
    modal_back_face_up(s, card).map_err(|name| InvalidAction::InvalidChoice {
        reason: crate::i18n::msg!(
            "errors-no-back-face-to-play",
            card = crate::i18n::Arg::name(&name)
        ),
    })
}

/// Rule 712.9: whether `card` (as it is now) may be played as a land by
/// one of its faces: its face that's up (outside the battlefield and the
/// stack, its front face, 712.6a), or the back face of a modal
/// double-faced card.
pub fn has_land_face(card: &CardDefinition) -> bool {
    card.is_land() || back_face_is_land(card)
}

/// Rule 712.9: `card` is a modal double-faced card, front face up, whose
/// back face is a land (it may be played as that face).
pub fn back_face_is_land(card: &CardDefinition) -> bool {
    card.is_modal_double_faced()
        && !card.is_back_face()
        && card.back_face_definition().is_some_and(|b| b.is_land())
}

/// Turns the modal double-faced card `card` (front face up) to its back
/// face; `Err` with its name when it has no such face.
fn modal_back_face_up(s: &mut GameState, card: ObjectId) -> Result<(), String> {
    let Some(obj) = s.object(card) else {
        return Err(String::new());
    };
    if !obj.card.is_modal_double_faced() || obj.card.is_back_face() {
        return Err(obj.card.name.clone());
    }
    let turned = obj.card.turned_over().expect("double-faced");
    if let Some(o) = s.object_mut(card) {
        o.card = Arc::new(turned);
    }
    Ok(())
}

/// Rules 712.8a / 712.6b: `card` is cast transformed: it's turned over to
/// its back face before anything about the spell is checked (712.8c: only
/// the face up on the stack is evaluated), and goes to the stack that way;
/// 712.6d: its mana value is still its front face's. Only a transforming
/// double-faced card (or a copy of one) with its front face up can be
/// (a Siege that's a token or another card's copy stays in exile, 310.12b).
pub(crate) fn cast_transformed(s: &mut GameState, card: ObjectId) -> Result<(), InvalidAction> {
    let obj = s.object(card).ok_or(InvalidAction::NoSuchObject(card))?;
    let transforming = obj
        .card
        .double_faced
        .as_ref()
        .is_some_and(|d| d.kind == DoubleFacedKind::Transforming && !d.back);
    if !transforming || obj.card.is_token {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-cant-cast-transformed",
                card = crate::i18n::Arg::name(&obj.card.name)
            ),
        });
    }
    let turned = obj.card.turned_over().expect("double-faced");
    if let Some(o) = s.object_mut(card) {
        o.card = Arc::new(turned);
    }
    Ok(())
}

/// Rules 701.27a / 712.15: `id` transforms (turns over to its other face,
/// staying the same object). `since`: for an ability of the permanent
/// itself, how many times it had transformed when that ability was put on
/// the stack or, for a delayed trigger, created (701.27g); it doesn't
/// transform if it has since. Returns whether it transformed.
pub(crate) fn transform(s: &mut GameState, id: ObjectId, since: Option<u32>) -> bool {
    // Rules 702.145b / 702.145e: daybound and nightbound permanents
    // transform only as day and night say (`day_night`).
    if crate::mechanics::day_night::cant_transform(s, id) || s.cant_transform(id) {
        return false;
    }
    transform_inner(s, id, since)
}

/// Rules 702.145b / 702.145e: a daybound or nightbound permanent
/// transforms "due to" that ability (`day_night`).
pub(crate) fn transform_unrestricted(s: &mut GameState, id: ObjectId) -> bool {
    // Rule 101.2: "can't transform" still wins.
    if s.cant_transform(id) {
        return false;
    }
    transform_inner(s, id, None)
}

/// `transform`, for an object transforming during the resolution of its
/// own ability: it turns over, and its "as this transforms into [this
/// face]" effects are returned instead of applied (rule 701.27i), for the
/// resolution to apply them right away, where they may ask choices ("it
/// becomes a copy of a creature card exiled with it"), followed by
/// `Effect::FinishTransforming`. `None` if it didn't transform.
pub(crate) fn transform_deferring(
    s: &mut GameState,
    id: ObjectId,
    since: Option<u32>,
) -> Option<Vec<Effect>> {
    if crate::mechanics::day_night::cant_transform(s, id) || s.cant_transform(id) {
        return None;
    }
    turn_over_transforming(s, id, since)
}

fn transform_inner(s: &mut GameState, id: ObjectId, since: Option<u32>) -> bool {
    let Some(actions) = turn_over_transforming(s, id, since) else {
        return false;
    };
    for effect in actions {
        let controller = s.object(id).map_or(PlayerId(0), |o| o.controller);
        let ctx = crate::state::ResolutionContext::new(controller, id);
        crate::engine::resolve::execute(s, &effect, &ctx);
    }
    finish_transforming(s, id);
    true
}

/// Rule 701.27b: transforming isn't turning face up or down: only
/// `Transformed` fires, never `TurnedFaceUp`; it fires once the "as this
/// transforms" effects are applied.
pub(crate) fn finish_transforming(s: &mut GameState, id: ObjectId) {
    triggers::fire(s, GameEvent::Transformed { object: id });
}

/// The object turns over; returns its "as this transforms into [this
/// face]" effects (rule 701.27i), or `None` if it doesn't transform.
fn turn_over_transforming(
    s: &mut GameState,
    id: ObjectId,
    since: Option<u32>,
) -> Option<Vec<Effect>> {
    let obj = s.object(id)?;
    // Rule 712.12a: a face-down permanent can't transform.
    if !obj.is_on_battlefield() || obj.face_down_as.is_some() {
        return None;
    }
    // Rule 701.27g: it already transformed after the ability that tries
    // to transform it was put on the stack.
    if since.is_some_and(|n| n != obj.transformations) {
        s.log(msg!(
            "log-transformed-since",
            card = Arg::name(obj.card.name.clone())
        ));
        return None;
    }
    let from = obj.card.name.clone();
    // Rule 731.2i: a merged permanent's double-faced components turn over.
    if obj.merged.is_some() {
        let Some(up) = crate::mechanics::merge::turn_components_over(s, id) else {
            s.log(msg!(
                "log-not-double-faced-transform",
                card = Arg::name(from)
            ));
            return None;
        };
        return Some(turned_over(s, id, from, Some(&up)));
    }
    // The card representing it: while it's a copy of something else,
    // `original_card` (707.5); the copy effect still applies after.
    let physical = obj.original_card.as_ref().unwrap_or(&obj.card);
    // Rules 701.27d / 712.7: only a double-faced card transforms.
    let Some(turned) = physical.turned_over() else {
        s.log(msg!(
            "log-not-double-faced-transform",
            card = Arg::name(obj.card.name.clone())
        ));
        return None;
    };
    // Rules 701.27e / 701.28e: not into an instant or sorcery face.
    if turned.has_type(CardType::Instant) || turned.has_type(CardType::Sorcery) {
        return None;
    }
    let obj = s.object_mut(id).expect("exists");
    if obj.original_card.is_some() {
        obj.original_card = Some(Arc::new(turned));
    } else {
        let (had, now) = (obj.card.abilities.len(), turned.abilities.len());
        obj.card = Arc::new(turned);
        crate::mechanics::merge::turn_ability_indexes(s, id, 0, 0, had, now);
    }
    Some(turned_over(s, id, from, None))
}

/// The permanent `id`, named `from` before, just turned over: the "as this
/// transforms into [this face]" effects it has now (rule 701.27i), of the
/// abilities `up` alone if that's what turned face up of a merged permanent.
fn turned_over(
    s: &mut GameState,
    id: ObjectId,
    from: String,
    up: Option<&[Ability]>,
) -> Vec<Effect> {
    // Rule 613.7g: it receives a new timestamp each time it transforms.
    let timestamp = s.next_timestamp;
    s.next_timestamp += 1;
    let obj = s.object_mut(id).expect("exists");
    obj.transformations += 1;
    obj.timestamp = timestamp;
    let to = obj.card.name.clone();
    s.log(msg!(
        "log-transforms",
        from = Arg::name(from),
        to = Arg::name(to)
    ));
    // Rule 701.27i: "as this transforms into [this face]" is applied while
    // it transforms, not afterward, by the abilities it has once turned.
    s.ability_list(id)
        .iter()
        .filter(|a| up.is_none_or(|up| up.contains(a)))
        .filter_map(|a| match a {
            Ability::Static(StaticAbility::AsTransformsInto { effect }) => Some((**effect).clone()),
            _ => None,
        })
        .collect()
}

/// Rule 712.11a: puts `card` onto the battlefield under `controller`'s
/// control with its back face up. A card that isn't double-faced stays in
/// its zone (as does one that can't enter, e.g. a back face that is an
/// instant or sorcery, 400.4a).
///
/// Rules 110.5b / 122.6a: `tapped`, it enters tapped; `counters`, it enters
/// with them.
pub(crate) fn put_onto_battlefield_transformed(
    s: &mut GameState,
    card: ObjectId,
    controller: PlayerId,
    tapped: bool,
    counters: Vec<(crate::object::CounterKind, u32)>,
    attach: Option<crate::target::Target>,
) -> Option<ObjectId> {
    let obj = s.object(card)?;
    let front = obj.card.clone();
    let Some(turned) = front.turned_over().filter(|t| t.is_back_face()) else {
        s.log(msg!(
            "log-not-double-faced-stays",
            card = Arg::name(front.name.clone())
        ));
        return None;
    };
    // Turned over as it moves, so what it will be on the battlefield (the
    // back face) is what's checked as it enters (614.12).
    if let Some(o) = s.object_mut(card) {
        o.card = Arc::new(turned);
        o.put_onto_battlefield_tapped = tapped;
        o.put_onto_battlefield_with = counters;
    }
    let entered = match attach {
        // Rule 303.4f: attached to that object.
        Some(crate::target::Target::Object(host)) => {
            zones::move_to_battlefield_attached(s, card, controller, host)
        }
        // Rules 303.4f / 702.5d: attached to that player (303.4h: unless it
        // isn't an Aura).
        Some(crate::target::Target::Player(p))
            if s.object(card)
                .is_some_and(|o| o.card.enchant_player().is_some()) =>
        {
            zones::move_to_battlefield_attached_to_player(s, card, controller, p)
        }
        _ => zones::move_to_battlefield(s, card, controller, false),
    };
    if entered.is_none()
        && let Some(o) = s.object_mut(card)
    {
        // It stayed where it was, front face up (712.6a).
        o.card = front;
        o.put_onto_battlefield_tapped = false;
        o.put_onto_battlefield_with.clear();
    }
    entered
}
