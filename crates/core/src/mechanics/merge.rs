//! Merging with permanents (rule 731): one permanent represented by
//! several cards and tokens. Mutate (702.140, `mechanics::mutate`) is the
//! keyword that does it.
//!
//! How it's built:
//! - 731.2: the permanent stays the object it was. `GameObject::merged`
//!   holds its components, and its `card` is computed from them, like a
//!   copy's: the topmost component's characteristics with every component's
//!   abilities (731.2a, 702.140e), so everything that reads a card's
//!   copiable values, a copy effect included, reads a merged permanent's.
//!   The abilities stay in the order the components arrived, whichever is
//!   on top, so an ability keeps its index when something merges ("only
//!   once each turn", abilities on the stack).
//! - 731.2a / 613.2a: merging is a layer 1 effect, applied in timestamp
//!   order with copy effects: one that applied before the last merge gives
//!   its values to the components that were there (`MergedPermanent::
//!   copied`), and what merged since is added to them; as it ends, the
//!   permanent is all of its components again.
//! - 731.2d: it's a token if its topmost component is.
//! - 731.2e-g: a component is face up or down (708); a face-down one gives
//!   no abilities. The permanent is as its topmost component is, and a
//!   face-down one still has its face-up components' abilities
//!   (`GameObject::values_after_layer_1`).
//! - 731.2h: each component is the half of a flip card its permanent's
//!   status says (`combined` makes a flip card of the whole, so
//!   `mechanics::flip` treats it like any).
//! - 731.2i-j: it isn't a double-faced permanent, but transforming it turns
//!   its double-faced components over (`turn_components_over`), and one with
//!   such a component can't be turned face down.
//! - 731.3: as it leaves the battlefield, one permanent leaves and each
//!   component is put into the new zone, like a melded permanent's two
//!   cards (713.8): `GameObject::represented_by` lists both kinds' for
//!   `zones::move_object`.

use crate::card::{CardDefinition, FlipCard};
use crate::ids::ObjectId;
use crate::object::{AbilityIdentity, GameObject, LinkedChoices};
use crate::state::{ContinuousEffectKind, GameState};
use std::sync::Arc;

/// Rule 731.2: what represents a merged permanent.
#[derive(
    Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
pub struct MergedPermanent {
    /// The cards and tokens, in the order they merged; the first is what
    /// the permanent was before anything did.
    pub components: Vec<Component>,
    /// Rules 707.2 / 613.2a: the copy effect that applies to it, if one
    /// does (the latest).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copied: Option<Copied>,
}

/// One card or token representing a merged permanent.
#[derive(
    Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
pub struct Component {
    /// What it is, with the face that's up (712.6).
    #[serde(with = "crate::saved_cards::card")]
    #[schemars(with = "crate::saved_cards::SavedCard")]
    pub card: Arc<CardDefinition>,
    /// It was put on top of the permanent as it merged, not under it: the
    /// last one that was is the topmost.
    pub on_top: bool,
    /// Rule 731.2e.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub face_down: bool,
    /// Rule 731.2a: when it merged (0 for what was there before).
    pub timestamp: u64,
}

/// The copiable values a copy effect gave the components a merged permanent
/// had then.
#[derive(
    Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
pub struct Copied {
    /// How many components it had.
    pub components: usize,
    #[serde(with = "crate::saved_cards::card")]
    #[schemars(with = "crate::saved_cards::SavedCard")]
    pub values: Arc<CardDefinition>,
}

/// The topmost of `components`: the last put on top, or the first.
fn topmost(components: &[Component]) -> &Component {
    let top = components.iter().rfind(|c| c.on_top);
    top.unwrap_or(&components[0])
}

impl MergedPermanent {
    /// Every card and token definition it holds.
    pub(crate) fn cards(&self) -> impl Iterator<Item = &CardDefinition> {
        let copied = self.copied.iter().map(|c| &*c.values);
        self.components.iter().map(|c| &*c.card).chain(copied)
    }

    /// Whether any component is face up.
    pub(crate) fn has_face_up(&self) -> bool {
        self.components.iter().any(|c| !c.face_down)
    }

    /// What a player who can't look at its face-down components is shown:
    /// `unknown` in their place (708.5).
    pub(crate) fn hide_face_down(&mut self, unknown: &Arc<CardDefinition>) {
        if let Some(copied) = &mut self.copied
            && topmost(&self.components[..copied.components]).face_down
        {
            copied.values = unknown.clone();
        }
        for c in self.components.iter_mut().filter(|c| c.face_down) {
            c.card = unknown.clone();
        }
    }

    /// The components, topmost first.
    fn topmost_first(&self) -> Vec<&Component> {
        let mut pile = std::collections::VecDeque::new();
        for c in &self.components {
            match c.on_top {
                true => pile.push_front(c),
                false => pile.push_back(c),
            }
        }
        pile.into()
    }

    /// Rules 731.2a / 702.140e: the characteristics of the topmost of what
    /// represents it, with all their abilities, in the order they merged;
    /// `copied` stands for the components its effect applied to. Rules 708.2 /
    /// 731.2e: a face-down one has no abilities, unless `face_down`, the
    /// permanent itself is face down: this is what it is face up (731.2f).
    fn combined(&self, copied: Option<&Copied>, face_down: bool, flipped: bool) -> CardDefinition {
        let half_up = |flipped: bool| {
            let half =
                |card: &Arc<CardDefinition>| crate::mechanics::flip::half(card.clone(), flipped);
            let (covered, since) = self
                .components
                .split_at(copied.map_or(0, |c| c.components.min(self.components.len())));
            let first = copied.map(|c| {
                let hidden = !covered.is_empty() && topmost(covered).face_down;
                (half(&c.values), hidden)
            });
            let layers: Vec<(Arc<CardDefinition>, bool)> = first
                .into_iter()
                .chain(since.iter().map(|c| (half(&c.card), c.face_down)))
                .collect();
            let top = match since.iter().rposition(|c| c.on_top) {
                Some(i) => i + layers.len() - since.len(),
                None => 0,
            };
            let mut card = (*layers[top].0).clone();
            card.abilities = layers
                .iter()
                .filter(|(_, hidden)| face_down || !hidden)
                .flat_map(|(card, _)| card.abilities.iter().cloned())
                .collect::<Vec<_>>()
                .into();
            // Rule 731.2i: it isn't a double-faced permanent.
            card.double_faced = None;
            card.flip = None;
            card
        };
        let mut card = half_up(flipped);
        // Rule 731.2h.
        let flips = self.components.iter().any(|c| c.card.flip.is_some())
            || copied.is_some_and(|c| c.values.flip.is_some());
        if flips {
            let mut other_half = half_up(!flipped);
            other_half.printing = None;
            other_half.is_token = false;
            card.flip = Some(Box::new(FlipCard {
                flipped,
                other_half,
            }));
        }
        card
    }

    /// Rules 731.2e / 702.140e: the abilities the permanent has while it's
    /// face down: its face-up components'. A copy effect gave the components
    /// it applied to no more than the face-down characteristics (613.2b).
    fn abilities_while_face_down(&self) -> impl Iterator<Item = &crate::ability::Ability> {
        self.components
            .iter()
            .skip(self.copied.as_ref().map_or(0, |c| c.components))
            .filter(|c| !c.face_down)
            .flat_map(|c| c.card.abilities.iter())
    }
}

/// Rule 731.2i: the component with its other face up, if it can transform: it's
/// face up (712.12a), and its other face isn't an instant or sorcery one
/// (701.27e).
fn turned(c: &Component) -> Option<CardDefinition> {
    let other = c.card.turned_over().filter(|_| !c.face_down)?;
    other.is_permanent_card().then_some(other)
}

impl GameObject {
    /// The cards and tokens that represent it, each as an object of its own
    /// would be, topmost first: a melded permanent's two cards (713.8), a
    /// merged permanent's components (731.3); empty for anything else.
    pub fn represented_by(&self) -> Vec<Arc<CardDefinition>> {
        self.representing().into_iter().map(|(c, _)| c).collect()
    }

    /// The same, each with whether it's face down there (708.9).
    pub(crate) fn representing(&self) -> Vec<(Arc<CardDefinition>, bool)> {
        let Some(merged) = &self.merged else {
            let down = self.face_down_as.is_some();
            return self.melded.iter().map(|c| (c.clone(), down)).collect();
        };
        let mut cards = vec![];
        for c in merged.topmost_first() {
            // The component that is a melded permanent is its two cards.
            if c.card.is_meld_back_face() && !c.card.is_token && !self.melded.is_empty() {
                cards.extend(self.melded.iter().map(|m| (m.clone(), c.face_down)));
            } else {
                cards.push((c.card.clone(), c.face_down));
            }
        }
        cards
    }

    /// Rule 731.2: whether one of its components satisfies `p`; false for
    /// one that isn't merged.
    pub(crate) fn any_component(&self, p: impl Fn(&CardDefinition) -> bool) -> bool {
        let merged = self.merged.as_ref();
        merged.is_some_and(|m| m.components.iter().any(|c| p(&c.card)))
    }

    /// Rules 613.2b / 708.2: `face_down`, its characteristics face down,
    /// with its face-up components' abilities (731.2e).
    pub(crate) fn with_face_up_components(
        &self,
        face_down: Arc<CardDefinition>,
    ) -> Arc<CardDefinition> {
        let Some(merged) = &self.merged else {
            return face_down;
        };
        let mut card = (*face_down).clone();
        for a in merged.abilities_while_face_down() {
            card.abilities.push(a.clone());
        }
        Arc::new(card)
    }

    /// Rules 613.2a / 731.2a: `values`, what a copy effect with `timestamp`
    /// gives it, with what merged since.
    pub(crate) fn copying_with_merged_since(
        &self,
        values: Arc<CardDefinition>,
        timestamp: u64,
    ) -> Arc<CardDefinition> {
        let Some(merged) = &self.merged else {
            return values;
        };
        let before = |c: &&Component| c.timestamp <= timestamp;
        let copied = Copied {
            components: merged.components.iter().filter(before).count(),
            values,
        };
        Arc::new(merged.combined(Some(&copied), self.face_down_as.is_some(), self.flipped))
    }
}

/// Computes the merged permanent's `card` and `original_card` from what
/// represents it, after any of that or its status changed.
fn refresh(o: &mut GameObject) {
    let Some(merged) = &o.merged else { return };
    let face_down = o.face_down_as.is_some();
    let own = Arc::new(merged.combined(None, face_down, o.flipped));
    (o.card, o.original_card) = match &merged.copied {
        None => (own, None),
        Some(copied) => (
            Arc::new(merged.combined(Some(copied), face_down, o.flipped)),
            Some(own),
        ),
    };
}

/// Rule 707.4: the permanent became a copy: its `card`, just set, holds
/// the values it copied.
pub(crate) fn became_a_copy(o: &mut GameObject) {
    let Some(merged) = &mut o.merged else { return };
    merged.copied = Some(Copied {
        components: merged.components.len(),
        values: o.card.clone(),
    });
    refresh(o);
}

/// What `ContinuousEffectKind::CopyEnds` keeps of the permanent a copy
/// effect begins to apply to: what it was copying already, if anything, and
/// the `choices` set aside for the while (607.5a).
pub(crate) fn copy_ends(o: &GameObject, choices: LinkedChoices) -> ContinuousEffectKind {
    let copied = o.merged.as_ref().and_then(|m| m.copied.as_ref());
    ContinuousEffectKind::CopyEnds {
        card: Box::new(copied.map_or_else(|| (*o.card).clone(), |c| (*c.values).clone())),
        original: o.original_card.as_deref().cloned().map(Box::new),
        components: copied.map_or(0, |c| c.components),
        choices: Box::new(choices),
    }
}

/// Rule 514.2: a copy effect on it ended: the copy effect before it
/// applies again, if there was one (`copy_ends`'s fields).
pub(crate) fn copy_ended(
    o: &mut GameObject,
    card: CardDefinition,
    original: Option<CardDefinition>,
    components: usize,
    choices: LinkedChoices,
) {
    // Rule 607.5a: its own abilities are linked to its own choices.
    o.replace_choices(choices);
    // What it is without the effects, now: it may have transformed since.
    let own = o.original_card.take();
    if let Some(merged) = &mut o.merged {
        // One that began before anything merged applied to the first alone.
        merged.copied = original.is_some().then(|| Copied {
            components: components.max(1),
            values: card.into(),
        });
        refresh(o);
        return;
    }
    (o.card, o.original_card) = match (original, own) {
        (None, own) => (own.unwrap_or_else(|| card.into()), None),
        (Some(original), own) => (card.into(), own.or_else(|| Some(original.into()))),
    };
    // Rule 710.4: one that flipped meanwhile stays flipped.
    o.set_half();
}

/// Rule 731.2: `card` merges with the permanent `host`, on top of it or
/// under it.
pub(crate) fn merge(s: &mut GameState, host: ObjectId, card: Arc<CardDefinition>, on_top: bool) {
    let timestamp = s.next_timestamp;
    let Some(o) = s.object_mut(host) else { return };
    let own_abilities = |o: &GameObject| o.values_after_layer_1().abilities.len();
    let had = own_abilities(o);
    // The names its own abilities are known by until something merges with
    // it, those of the face that's down too (`layers::identity`).
    let mut known_by = vec![];
    if o.merged.is_none() {
        known_by.push((o.values_after_layer_1().name.clone(), 0));
        let physical = o.original_card.as_ref().unwrap_or(&o.card);
        known_by.extend(physical.turned_over().map(|back| (back.name, FACE_DOWN)));
        let copied = o.original_card.is_some().then(|| Copied {
            components: 1,
            values: o.card.clone(),
        });
        o.merged = Some(Box::new(MergedPermanent {
            components: vec![Component {
                card: o.original_card.clone().unwrap_or_else(|| o.card.clone()),
                on_top: false,
                face_down: o.face_down_as.is_some(),
                timestamp: 0,
            }],
            copied,
        }));
    }
    let merged = o.merged.as_mut().expect("just made");
    merged.components.push(Component {
        card,
        on_top,
        face_down: false,
        timestamp,
    });
    if on_top {
        // Rule 731.2e: it isn't turned face up, it just is.
        o.face_down = false;
        o.face_down_as = None;
    }
    refresh(o);
    let added = own_abilities(o) as isize - had as isize;
    s.next_timestamp += 1;
    rename_identities(s, host, |card, index| {
        let from = known_by.iter().find(|(name, _)| name == card);
        if let Some((_, from)) = from {
            card.clear();
            *index += from;
        }
    });
    // The abilities effects gave it come after its own.
    move_ability_indexes(s, host, had, added);
}

/// Rule 731.2f: the merged permanent was turned face up or down: every
/// component is.
pub(crate) fn turned_face(o: &mut GameObject) {
    let face_down = o.face_down_as.is_some();
    let Some(merged) = &mut o.merged else { return };
    for c in &mut merged.components {
        c.face_down = face_down;
    }
    refresh(o);
}

/// Rule 731.2i: the merged permanent `id` transforms: each of its
/// double-faced components turns over. Returns the abilities of the faces
/// now up; `None` if it has no such component.
pub(crate) fn turn_components_over(
    s: &mut GameState,
    id: ObjectId,
) -> Option<Vec<crate::ability::Ability>> {
    let o = s.object_mut(id)?;
    let merged = o.merged.as_mut()?;
    let copied = merged.copied.as_ref();
    // The components a copy effect applies to keep the copied values.
    let covered = copied.map_or(0, |c| c.components);
    let mut index = copied.map_or(0, |c| c.values.abilities.len());
    let mut any = false;
    let mut up = vec![];
    // Which faces turn, where their abilities begin, how many the face
    // going down has and how many the one coming up.
    let mut turns = vec![];
    for (i, c) in merged.components.iter_mut().enumerate() {
        let had = c.card.abilities.len();
        let shows = i >= covered && !c.face_down;
        let from = index;
        if shows {
            index += had;
        }
        let Some(turned) = turned(c) else { continue };
        any = true;
        if shows {
            turns.push((i, from, had, turned.abilities.len()));
            up.extend(turned.abilities.iter().cloned());
        }
        c.card = Arc::new(turned);
    }
    if !any {
        return None;
    }
    refresh(o);
    for (component, from, had, now) in turns.into_iter().rev() {
        turn_ability_indexes(s, id, component, from, had, now);
    }
    Some(up)
}

/// The abilities of `id` from index `from` on are `by` further.
fn move_ability_indexes(s: &mut GameState, id: ObjectId, from: usize, by: isize) {
    reindex_abilities(s, id, |i| match (from..FACE_DOWN).contains(&i) {
        true => i.saturating_add_signed(by),
        false => i,
    });
}

/// Where the indexes of abilities no longer there begin: those of a face
/// that isn't up, for each component.
const FACE_DOWN: usize = 1 << 16;

/// Rule 712.8: the double-faced card that is this `component` of `id` (0 if
/// it isn't merged) turned over: the `had` abilities from index `from` on
/// went with their face, and the other face's `now` are there instead. Each
/// ability is itself again when its face is (602.5b).
pub(crate) fn turn_ability_indexes(
    s: &mut GameState,
    id: ObjectId,
    component: usize,
    from: usize,
    had: usize,
    now: usize,
) {
    let down = FACE_DOWN * (component + 1);
    reindex_abilities(s, id, |i| {
        if (from..from + had).contains(&i) {
            down + i - from
        } else if (down..down + now).contains(&i) {
            from + i - down
        } else if (from + had..FACE_DOWN).contains(&i) {
            i + now - had
        } else {
            i
        }
    });
}

/// The abilities of `id` have other indexes, `moved` of what they were: what
/// is kept about them by index goes with them ("only once each turn", 602.5b;
/// abilities on the stack).
fn reindex_abilities(s: &mut GameState, id: ObjectId, moved: impl Fn(usize) -> usize) {
    // A merged permanent's own; another's are known by the face they're on.
    rename_identities(s, id, |card, index| {
        if card.is_empty() {
            *index = moved(*index);
        }
    });
    for t in s.pending_triggers.iter_mut().filter(|t| t.source == id) {
        t.ability_index = t.ability_index.map(&moved);
    }
    for e in &mut s.stack {
        let from_it =
            matches!(&e.source, crate::stack::StackSource::Ability { source, .. } if *source == id);
        if from_it {
            e.ability_index = e.ability_index.map(&moved);
        }
    }
}

/// `rename` is given the card and index of each of `id`'s own abilities
/// something is kept about ("only once each turn", 602.5b; abilities
/// waiting and on the stack), those `id` gives other objects included.
fn rename_identities(s: &mut GameState, id: ObjectId, rename: impl Fn(&mut String, &mut usize)) {
    fn own(
        identity: &mut AbilityIdentity,
        of: ObjectId,
        id: ObjectId,
    ) -> Option<(&mut String, &mut usize)> {
        match identity {
            AbilityIdentity::Own { card, index } if of == id => Some((card, index)),
            AbilityIdentity::From {
                object, ability, ..
            } => own(ability, *object, id),
            _ => None,
        }
    }
    let rename = |identity: &mut AbilityIdentity, of| {
        if let Some((card, index)) = own(identity, of, id) {
            rename(card, index);
        }
    };
    let noted: Vec<ObjectId> = s
        .objects
        .values()
        .filter(|o| {
            !(o.abilities_activated_this_turn.is_empty()
                && o.abilities_activated_ever.is_empty()
                && o.triggers_fired_this_turn.is_empty()
                && o.triggers_fired_ever.is_empty()
                && o.done_once_this_turn.is_empty()
                && o.ability_resolutions_this_turn.is_empty())
        })
        .map(|o| o.id)
        .collect();
    for of in noted {
        let Some(o) = s.object_mut(of) else { continue };
        for list in [
            &mut o.abilities_activated_this_turn,
            &mut o.abilities_activated_ever,
            &mut o.triggers_fired_this_turn,
            &mut o.triggers_fired_ever,
            &mut o.done_once_this_turn,
        ] {
            for identity in list.iter_mut() {
                rename(identity, of);
            }
        }
        for (identity, _) in &mut o.ability_resolutions_this_turn {
            rename(identity, of);
        }
    }
    for t in &mut s.pending_triggers {
        let source = t.source;
        if let Some(identity) = &mut t.ability_identity {
            rename(identity, source);
        }
    }
    for e in &mut s.stack {
        if let crate::stack::StackSource::Ability { source, .. } = &e.source
            && let source = *source
            && let Some(identity) = &mut e.ability_identity
        {
            rename(identity, source);
        }
    }
}
