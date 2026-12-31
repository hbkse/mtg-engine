//! Madness (rules 702.35, 702.35a-b): "Madness [cost]" means "If a player
//! would discard this card, that player discards it, but exiles it instead
//! of putting it into their graveyard" and "When this card is exiled this
//! way, its owner may cast it by paying [cost] rather than paying its mana
//! cost. If that player doesn't, they put this card into their graveyard."
//!
//! - The keyword is `Ability::Madness(cost)` (`Ability::madness`), the part
//!   of its cost that isn't mana `Ability::MadnessAdditionalCost` after it
//!   (`CardDefinition::with_madness_costs`); a static
//!   ability may grant it to cards in a hand (layer 6), so the card's
//!   current abilities count.
//! - Rule 702.35a, the static part: a replacement on the discard, through
//!   `zones::discard` ([`abilities`], [`discard_into_exile`]); with several
//!   madness abilities, the player chooses which exiles it (616.1): the card is still discarded (the discard
//!   event fires, with the exiled card), but it goes to exile.
//! - The trigger (603.2, 603.3a: controlled by the card's owner, who
//!   controlled it as it was exiled): `Effect::CastIfAble` with the madness
//!   cost (`AlternativeCost::Madness`, an `OfferedCost`:
//!   `mechanics::offered_cost`, 702.35b, so other costs such as convoke
//!   still apply to it), cast during the resolution (608.2g, so timing
//!   doesn't matter), then the card, if it's still that exiled card
//!   (400.7), is put into its owner's graveyard. The cost rides on the
//!   trigger.
//! - The discard event names the exiled card, then the card it becomes when
//!   the trigger puts it into the graveyard ([`left_exile`], 702.35c).

use crate::ability::{Ability, Cost, KeywordCost};
use crate::action::AlternativeCost;
use crate::card::CardDefinition;
use crate::effect::{Effect, Objects, OfferedCost, PlayerRef};
use crate::engine::zones;
use crate::event::GameEvent;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::ManaCost;
use crate::state::{GameState, PendingTrigger};
use crate::target::{ObjectFilter, Target};
use crate::zone::Zone;

impl Ability {
    /// Madness [cost] (rule 702.35a).
    pub fn madness(cost: &str) -> Ability {
        Ability::Madness(KeywordCost::Mana(
            ManaCost::parse(cost).expect("bad madness cost"),
        ))
    }

    /// "[It has] madness. Its madness cost is equal to its mana cost" (rule
    /// 702.35a, as a granted ability, 613.1f).
    pub fn madness_equal_to_mana_cost() -> Ability {
        Ability::Madness(KeywordCost::ItsManaCost)
    }
}

impl CardDefinition {
    /// "Madness—{2}{B}, Pay 8 life" (rule 702.35a): the mana of its madness
    /// cost, and the rest of it.
    pub fn with_madness_costs(mut self, mana: &str, other: Vec<Cost>) -> Self {
        self.abilities.push(Ability::madness(mana));
        self.abilities
            .extend(other.into_iter().map(Ability::MadnessAdditionalCost));
        self
    }
}

/// The costs of the madness ability at `index` among `abilities`: its cost,
/// and its parts that aren't mana, up to any other instance's.
fn costs(abilities: &[Ability], index: usize) -> Option<(&KeywordCost, Vec<Cost>)> {
    let Some(Ability::Madness(cost)) = abilities.get(index) else {
        return None;
    };
    let other = abilities[index + 1..]
        .iter()
        .take_while(|a| !matches!(a, Ability::Madness(_)))
        .filter_map(|a| match a {
            Ability::MadnessAdditionalCost(c) => Some(c.clone()),
            _ => None,
        })
        .collect();
    Some((cost, other))
}

/// What a card may be cast for with this madness cost, in words: "{1}{R}", or
/// "{3} or {W}" for its halves or faces. Empty for a cost that can't be paid
/// (118.6).
fn in_words(mana: &[ManaCost], other: &[Cost]) -> String {
    let each: Vec<String> = mana
        .iter()
        .map(|c| {
            let costs: Vec<Cost> = std::iter::once(Cost::Mana(c.clone()))
                .chain(other.iter().cloned())
                .collect();
            crate::queries::describe::costs_list(&costs)
        })
        .collect();
    crate::queries::describe::or_list(&each)
}

/// Rule 702.35a: the madness abilities of `card` in `player`'s hand, each by
/// its position among the card's abilities and its costs in words.
pub(crate) fn abilities(s: &GameState, player: PlayerId, card: ObjectId) -> Vec<(usize, String)> {
    if s.object(card).map(|o| o.zone) != Some(Zone::Hand(player)) {
        return vec![];
    }
    let abilities = s.ability_list(card);
    (0..abilities.len())
        .filter_map(|i| {
            let (cost, other) = costs(&abilities, i)?;
            let mana = super::miracle::costs_by_face(s, card, cost);
            Some((i, in_words(&mana, &other)))
        })
        .collect()
}

/// Rule 702.35a: `card`, discarded from its owner's hand, is exiled instead
/// of put into their graveyard by the madness ability at `index` among its
/// abilities, whose trigger is queued. Returns the exiled card.
pub(crate) fn discard_into_exile(
    s: &mut GameState,
    card: ObjectId,
    index: usize,
) -> Option<ObjectId> {
    let owner = s.object(card)?.owner;
    let abilities = s.ability_list(card);
    let (cost, other) = costs(&abilities, index)?;
    let cost = cost.clone();
    // Rule 118.6: a cost equal to the mana cost of a card with none can't
    // be paid; the card is still exiled, and its trigger only puts it into
    // the graveyard.
    let mana = super::miracle::costs_by_face(s, card, &cost);
    let cost_words = in_words(&mana, &other);
    let name = s.name_of(card);
    s.log(msg!(
        "log-madness-exile",
        card = crate::mechanics::face_down::name_arg(&name),
        cost = cost_words.clone()
    ));
    let exiled = zones::move_object(s, card, Zone::Exile);
    // "When this card is exiled this way".
    if let Some(id) = exiled
        && let Some(o) = s.object_mut(id)
        && o.zone == Zone::Exile
    {
        o.exiled_by_madness = true;
        s.pending_triggers.push(PendingTrigger {
            doubled_by: vec![],
            source_found: None,
            target_chooser: None,
            source_transformations: None,
            controller: owner,
            source: id,
            source_name: name,
            targets: vec![],
            effect: Effect::seq(
                mana.first()
                    .map(|first| Effect::CastIfAble {
less: 0,
                        what: Objects::This,
                        player: PlayerRef::Controller,
                        free: false,
                        optional: true,
                        exiled_instead_of_graveyard: false,
                        cost: Some(OfferedCost {
                            other,
                            // Rules 709.3a / 712.11b: "equal to its mana
                            // cost", of the half or face that is cast.
                            by_face: Some(cost).filter(|c| !matches!(c, KeywordCost::Mana(_))),
                            ..OfferedCost::keyword(AlternativeCost::Madness, first.clone())
                        }),
                        any_mana: false,
                        transformed: false,
                        face_down: false,
                        spell_max_mana_value: None,
                        spells: None,
                    })
                    .into_iter()
                    // "If that player doesn't, they put this card into their
                    // graveyard": only the card still exiled this way (400.7).
                    .chain(std::iter::once(Effect::PutIntoGraveyard(Objects::Matching(
                        ObjectFilter::card_in_exile().this(),
                    ))))
                    .collect(),
            ),
            triggering: Some(Target::Object(id)),
            triggering_player: None,
            triggering_related: None,
            triggering_targets: None,
            event_amount: 0,
            event_excess: 0,
            event_mana: vec![],
            votes: vec![],
            event_counters: vec![],
            preset_targets: vec![],
            outer_roles: Default::default(),
            ability_index: None,
            ability_identity: None,
            created_by: None,
            text: Some(format!(
                "When this card is exiled this way, its owner may cast it by paying {cost_words} rather than paying its mana cost. If that player doesn't, they put this card into their graveyard."
            )),
            modes: vec![],
            modes_once: false,
            modes_choose: 0,
            modes_up_to: false,
            modes_min: 0,
            modes_once_each_turn: false,
            modes_at_random: false,
            modes_choose_amount: None,
            modes_chosen: vec![],
            batch: None,
            x: 0,
            group: None,
            group_objects: vec![],
            ability_id: None,
            backup: false,
            granted_by: None,
        });
    }
    exiled
}

/// Rules 400.7k / 702.35c: the card madness exiled as `was` left exile, to
/// `to`, without being cast: what refers to the discarded card finds it in
/// the public zone it was moved to.
pub(crate) fn left_exile(s: &mut GameState, was: ObjectId, now: ObjectId, to: Zone) {
    if matches!(to, Zone::Stack | Zone::Hand(_) | Zone::Library(_)) {
        return;
    }
    for e in s.history.this_turn.events_mut() {
        if let GameEvent::Discarded { card, .. } | GameEvent::Cycled { card, .. } = e
            && *card == was
        {
            *card = now;
        }
    }
    for entry in &mut s.stack {
        entry.roles.replace(was, now);
    }
    for t in &mut s.pending_triggers {
        if t.triggering == Some(Target::Object(was)) {
            t.triggering = Some(Target::Object(now));
        }
        t.outer_roles.replace(was, now);
    }
    for d in &mut s.delayed_triggers {
        d.outer_roles.replace(was, now);
    }
}
