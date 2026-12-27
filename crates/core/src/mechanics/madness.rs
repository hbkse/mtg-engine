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
//!   the extension point `mechanics::discarded_instead`
//!   ([`discard_into_exile`]): the card is still discarded (the discard
//!   event fires, with the exiled card), but it goes to exile.
//! - The trigger (603.2, 603.3a: controlled by the card's owner, who
//!   controlled it as it was exiled): `Effect::CastIfAble` with the madness
//!   cost (`AlternativeCost::Madness`, an `OfferedCost`:
//!   `mechanics::offered_cost`, 702.35b, so other costs such as convoke
//!   still apply to it), cast during the resolution (608.2g, so timing
//!   doesn't matter), then the card, if it's still that exiled card
//!   (400.7), is put into its owner's graveyard. The cost rides on the
//!   trigger.
//! - The discard event names the exiled card. (Finding that card
//!   again once the trigger put it into a graveyard, is in
//!   `rules/SKIPPED.md`: no card refers to a discarded card that late.)

use crate::ability::{Ability, Cost, KeywordCost};
use crate::action::AlternativeCost;
use crate::card::CardDefinition;
use crate::effect::{Effect, Objects, OfferedCost, PlayerRef};
use crate::engine::zones;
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

/// Rule 702.35a: `player` discards `card` from their hand; if it has
/// madness, it's exiled instead of put into their graveyard and its
/// trigger is queued. Returns the exiled card, or `None` when madness
/// doesn't apply.
pub(crate) fn discard_into_exile(
    s: &mut GameState,
    player: PlayerId,
    card: ObjectId,
) -> Option<Option<ObjectId>> {
    let obj = s.object(card)?;
    if obj.zone != Zone::Hand(player) {
        return None;
    }
    let owner = obj.owner;
    let abilities = s.ability_list(card);
    let mut abilities = abilities
        .iter()
        .skip_while(|a| !matches!(a, Ability::Madness(_)));
    let Some(Ability::Madness(cost)) = abilities.next() else {
        return None;
    };
    // The rest of that madness cost, up to any other instance's.
    let other: Vec<Cost> = abilities
        .take_while(|a| !matches!(a, Ability::Madness(_)))
        .filter_map(|a| match a {
            Ability::MadnessAdditionalCost(c) => Some(c.clone()),
            _ => None,
        })
        .collect();
    // Rule 118.6: a cost equal to the mana cost of a card with none can't
    // be paid; the card is still exiled, and its trigger only puts it into
    // the graveyard.
    let cost = cost.for_card(&obj.card);
    let cost_words = cost.as_ref().map_or_else(String::new, |c| {
        let costs: Vec<Cost> = std::iter::once(Cost::Mana(c.clone()))
            .chain(other.iter().cloned())
            .collect();
        crate::queries::describe::costs_list(&costs)
    });
    let name = s.name_of(card);
    s.log(msg!(
        "log-madness-exile",
        card = crate::mechanics::face_down::name_arg(&name),
        cost = cost_words.clone()
    ));
    let exiled = zones::move_object(s, card, Zone::Exile);
    // "When this card is exiled this way".
    if let Some(id) = exiled
        && s.object(id).is_some_and(|o| o.zone == Zone::Exile)
    {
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
                cost.iter()
                    .map(|cost| Effect::CastIfAble {
less: 0,
                        what: Objects::This,
                        player: PlayerRef::Controller,
                        free: false,
                        optional: true,
                        exiled_instead_of_graveyard: false,
                        cost: Some(OfferedCost {
                            other: other.clone(),
                            ..OfferedCost::keyword(AlternativeCost::Madness, cost.clone())
                        }),
                        any_mana: false,
                        transformed: false,
                        face_down: false,
                        spell_max_mana_value: None,
                        spells: None,
                    })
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
    Some(exiled)
}
