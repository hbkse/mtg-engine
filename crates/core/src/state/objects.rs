//! New objects, and objects as they last existed (rules 400.7, 608.2h).

use super::GameState;
use crate::card::CardDefinition;
use crate::ids::{ObjectId, PlayerId};
use crate::object::GameObject;
use crate::zone::Zone;
use std::collections::BTreeMap;

impl GameState {
    // ----- internal helpers ---------------------------------------------

    pub(crate) fn new_object(
        &mut self,
        card: impl Into<std::sync::Arc<CardDefinition>>,
        owner: PlayerId,
        zone: Zone,
    ) -> ObjectId {
        let id = ObjectId(self.next_object_id);
        self.next_object_id += 1;
        self.insert_object(id, card.into(), owner, zone)
    }

    /// The object standing for an effect that only makes a rule
    /// (`Effect::rule_about`), in the command zone. It's numbered from the top, by
    /// timestamp, so that it changes no other object's number: recorded
    /// actions name those.
    pub(crate) fn new_rule_holder(&mut self, card: CardDefinition, player: PlayerId) -> ObjectId {
        let id = ObjectId(u32::MAX - self.next_timestamp as u32);
        self.insert_object(id, card.into(), player, Zone::Command)
    }

    pub(crate) fn insert_object(
        &mut self,
        id: ObjectId,
        card: std::sync::Arc<CardDefinition>,
        owner: PlayerId,
        zone: Zone,
    ) -> ObjectId {
        let flipped = card.is_bottom_half();
        let timestamp = self.next_timestamp;
        self.next_timestamp += 1;
        let zone_entered_turn = self.turn.number;
        self.objects.insert(
            id,
            GameObject {
                id,
                card,
                owner,
                controller: owner,
                base_controller: None,
                zone,
                tapped: false,
                damage: 0,
                damage_by_source: Default::default(),
                deathtouch_damage: false,
                counters: BTreeMap::new(),
                counter_timestamps: BTreeMap::new(),
                summoning_sick: true,
                attacking: None,
                blocking: vec![],
                blocked: false,
                banded_with: vec![],
                timestamp,
                kicked: false,
                kicked_with: 0,
                attached_to_player: None,
                attached_to: None,
                abilities_activated_this_turn: vec![],
                permission_used_this_turn: false,
                permanent_types_played_this_turn: vec![],
                exiled_with: vec![],
                exiled_until_leaves: vec![],
                exiled_by_ability_of: None,
                linked_objects: vec![],
                life_paid_on_entry: None,
                chosen_parity: None,
                chosen_direction: None,
                chosen_copy_values: None,
                noted_mana: None,
                noted_amount: vec![],
                noted_types: vec![],
                stored_results: vec![],
                cast: false,
                cast_from_hand: false,
                cast_from_graveyard: false,
                cast_when_sorcery_couldnt: false,
                held_as_cast: vec![],
                played_enters_tapped: false,
                put_onto_battlefield_tapped: false,
                put_onto_battlefield_enchanting: None,
                put_onto_battlefield_with: vec![],
                put_onto_battlefield_with_if: vec![],
                crafted_with: vec![],
                delved: vec![],
                exiled_to_escape: vec![],
                x: 0,
                triggers_fired_this_turn: vec![],
                triggers_fired_ever: vec![],
                done_once_this_turn: vec![],
                ability_resolutions_this_turn: vec![],
                zone_entered_turn,
                chosen_modes: vec![],
                chosen_modes_this_turn: vec![],
                chosen_cards: vec![],
                adapts_as_though_no_counters: false,
                previous_id: None,
                abilities_activated_ever: vec![],
                is_copy: false,
                embalmed: false,
                being_cycled: false,
                kept_targets: vec![],
                chosen_creature_type: None,
                second_chosen_type: None,
                chosen_color: None,
                second_chosen_color: None,
                chosen_name: None,
                second_chosen_name: None,
                earlier_chosen_names: vec![],
                chosen_secretly_by: None,
                chosen_anchor: None,
                words_chosen: vec![],
                chosen_card_type: None,
                chosen_player: None,
                player_chosen_secretly_by: None,
                last_targeted: None,
                protector: None,
                chosen_number: None,
                numbers_chosen: vec![],
                greatest_noted: None,
                venture_room: None,
                remembered: vec![],
                crewed_by: vec![],
                face_down: false,
                turned_up_to_play: false,
                face_down_as: None,
                flipped,
                plotted_turn: None,
                original_card: None,
                copiable_as_it_left: None,
                base_power_as_it_left: None,
                base_toughness_as_it_left: None,
                gives_player_abilities: false,
                emblem_from: None,
                origin: None,
                prepared: None,
                on_adventure: None,
                hidden_away: false,
                cast_from_zone: None,
                cast_by_its_permission: false,
                cast_by: None,
                land_played_by: None,
                spell_it_was: None,
                entered_from: None,
                already_attached: None,
                put_by: None,
                alternative_cost_paid: None,
                warped_turn: None,
                airbent: false,
                remembered_spell: None,
                is_remembered_spell: false,
                foretold_turn: None,
                was_foretold: false,
                exiled_by_madness: false,
                foretell_cost: None,
                dealt_combat_damage: false,
                dealt_damage: false,
                paired: None,
                created_by: None,
                class_level: None,
                unlocked: vec![],
                encoded: vec![],
                haunting: None,
                devoured: vec![],
                costs_paid: Default::default(),
                enters_attacking: None,
                mana_spent_to_cast: vec![],
                mana_spent_snow: vec![],
                mana_spent_on_x: vec![],
                mana_spent_sources: vec![],
                helped_by: None,
                suspected: false,
                sector: None,
                noted_card: None,
                goaded_as_it_left: vec![],
                alone_in_combat_as_it_left: false,
                harnessed: false,
                renowned: false,
                monstrous: false,
                ring_bearer_of: None,
                tribute_paid: false,
                bestowed: false,
                mutating: false,
                merged: None,
                solved: false,
                saddled: false,
                saddled_by: vec![],
                transformations: 0,
                attachments_when_left: vec![],
                attachment_ids_when_left: vec![],
                revealed: vec![],
                known_to: vec![],
                phased_out: None,
                melded: vec![],
            }
            .into(),
        );
        id
    }

    /// Power of the object now, or as it last existed on the battlefield
    /// (rules 608.2h / 113.7a: its characteristics then, layers applied),
    /// for "damage equal to its power" after it was sacrificed as a cost, or
    /// "its power" of a creature that died (found as the card it became,
    /// which is keyed to the same last known information).
    pub fn last_known_power(&self, id: ObjectId) -> Option<i32> {
        match self.last_known_info(id) {
            // Rule 208.3: a noncreature permanent had none.
            Some(lk) if lk.is_on_battlefield() && !lk.card.is_creature() => None,
            Some(lk) => lk.card.power,
            None => self.power(id),
        }
    }

    /// Toughness, as `last_known_power`.
    pub fn last_known_toughness(&self, id: ObjectId) -> Option<i32> {
        match self.last_known_info(id) {
            Some(lk) if lk.is_on_battlefield() && !lk.card.is_creature() => None,
            Some(lk) => lk.card.toughness,
            None => self.toughness(id),
        }
    }

    /// Base power (rule 208.4b), as `last_known_power`.
    pub fn last_known_base_power(&self, id: ObjectId) -> Option<i32> {
        match self.last_known_info(id) {
            Some(lk) if !lk.card.is_creature() => None,
            Some(lk) => lk.base_power_as_it_left.or(lk.card.power),
            None => self.base_power(id),
        }
    }

    /// Base toughness (rule 208.4b), as `last_known_power`.
    pub fn last_known_base_toughness(&self, id: ObjectId) -> Option<i32> {
        match self.last_known_info(id) {
            Some(lk) if !lk.card.is_creature() => None,
            Some(lk) => lk.base_toughness_as_it_left.or(lk.card.toughness),
            None => self.base_toughness(id),
        }
    }

    /// Rules 113.7a / 608.2h: the last known information of an object that
    /// left the battlefield (or the stack), unless it is on the battlefield
    /// now (its current information).
    pub(super) fn last_known_info(&self, id: ObjectId) -> Option<&GameObject> {
        if self.object(id).is_some_and(|o| o.is_on_battlefield()) {
            return None;
        }
        self.last_known.get(&id).map(|o| &**o)
    }

    /// Rules 400.7 / 608.2h: a card chosen in a graveyard is that card, not
    /// the permanent it was before it died: its information is its current
    /// one while it's there, and as it last existed there once it has left.
    /// `None` for an object that isn't, and didn't last leave, a graveyard.
    pub fn as_graveyard_card(&self, id: ObjectId) -> Option<&GameObject> {
        match self.object(id) {
            Some(o) => matches!(o.zone, Zone::Graveyard(_)).then_some(o),
            None => self
                .last_known_off_battlefield(id)
                .or_else(|| self.last_known.get(&id).map(|o| &**o))
                .filter(|o| matches!(o.zone, Zone::Graveyard(_))),
        }
    }

    /// The card `id` is, as it is anywhere but the battlefield and the
    /// stack: its own characteristics, front face up and unflipped,
    /// whatever the permanent or spell it is now copies, transformed into
    /// or was cast as (rules 400.7, 707.2, 710.2, 712.8a). One that has
    /// moved on since is still that card (608.2h). `None` for a token or a
    /// copy of a spell, which aren't cards (108.2b).
    pub(crate) fn card_it_is(
        &self,
        id: ObjectId,
    ) -> Option<std::sync::Arc<crate::card::CardDefinition>> {
        let o = self
            .object(id)
            .or_else(|| self.last_known_off_battlefield(id))
            .or_else(|| self.last_known.get(&id).map(|o| &**o))?;
        // Rule 608.2h: last known information keeps the characteristics it
        // had in `card`, and apart from them the card itself.
        let card = o
            .original_card
            .as_ref()
            .or(o.copiable_as_it_left.as_ref())
            .unwrap_or(&o.card);
        if card.is_token || o.is_copy {
            return None;
        }
        Some(crate::mechanics::flip::half(
            crate::mechanics::double_faced::front_face(card.clone()),
            false,
        ))
    }

    /// Rules 608.2h / 400.7: a card that is gone from the graveyard, exile
    /// or command zone it had this id in, after dying (or leaving the
    /// battlefield) earlier this turn: as it last existed in that zone.
    /// `last_known_object` gives the permanent it was instead, for that
    /// permanent's "this" abilities (603.10a).
    pub fn last_known_off_battlefield(&self, id: ObjectId) -> Option<&GameObject> {
        if self.object(id).is_some() {
            return None;
        }
        self.last_known_off_battlefield.get(&id).map(|o| &**o)
    }

    /// Where "this card" is now: the object itself, or the object it became
    /// after one zone change (rule 400.7), for abilities that refer to the
    /// card after it left the battlefield ("return this card to its owner's
    /// hand"). Rule 400.7e: an ability that triggered on the object moving
    /// finds the new object this way. Rules 603.6e / 400.7f: an Aura's "when
    /// enchanted creature dies" ability finds the Aura card in its owner's
    /// graveyard this way, after state-based actions put it there.
    pub fn current_id(&self, id: ObjectId) -> Option<ObjectId> {
        if self.objects.contains_key(&id) {
            return Some(id);
        }
        self.objects
            .values()
            .find(|o| o.came_from(id))
            .map(|o| o.id)
    }

    /// Rule 603.7c: whether a delayed triggered ability yet to trigger (or
    /// that will again) is about this object.
    pub(crate) fn delayed_trigger_refers_to(&self, id: ObjectId) -> bool {
        let object = crate::target::Target::Object(id);
        self.delayed_triggers
            .iter()
            .any(|d| d.targets.contains(&object) || d.outer_roles.names(&object))
    }

    /// Whether `id` is a spell on the stack, not one resolving.
    pub(crate) fn is_spell_on_stack(&self, id: ObjectId) -> bool {
        self.stack
            .iter()
            .any(|e| e.source == crate::stack::StackSource::Spell(id))
    }

    /// Removes the spell `id`'s entry from the stack as the spell leaves it
    /// other than by resolving (countered, exiled, returned), keeping it in
    /// `left_stack` (rules 608.2h / 707.10). `None` if it isn't a spell on
    /// the stack.
    pub(crate) fn take_spell_entry(&mut self, id: ObjectId) -> Option<crate::stack::StackEntry> {
        let pos = self
            .stack
            .iter()
            .position(|e| matches!(e.source, crate::stack::StackSource::Spell(x) if x == id))?;
        let entry = self.stack.remove(pos);
        self.left_stack.push(entry.clone());
        Some(entry)
    }

    /// The object as it is now, or as it last existed on the battlefield if
    /// it left this turn (rules 113.7a, 608.2h).
    pub fn last_known_object(&self, id: ObjectId) -> Option<&GameObject> {
        self.object(id)
            .filter(|o| o.is_on_battlefield())
            .or_else(|| self.last_known.get(&id).map(|o| &**o))
            .or_else(|| self.object(id))
    }
}
