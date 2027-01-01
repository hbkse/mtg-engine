//! Spells and abilities on the stack, and their targets (rules 113, 115, 405).

use super::{Decision, GameState, ResolutionContext};
use crate::ability::{Ability, StaticAbility};
use crate::card::CardDefinition;
use crate::engine::asker::{Asker, ChosenTargets};
use crate::engine::targets;
use crate::ids::{ObjectId, PlayerId};
use crate::stack::TargetedBy;
use crate::target::{Target, TargetSpec};
use crate::zone::Zone;

impl GameState {
    /// The activated and triggered abilities on the stack, the one that's
    /// resolving among them (rule 608.2n).
    pub(crate) fn abilities_on_stack(&self) -> impl Iterator<Item = &crate::stack::StackEntry> {
        self.stack
            .iter()
            .chain(self.resolving_ability.as_deref())
            .filter(|e| e.ability_id.is_some())
    }

    /// The ability with this `ability_id`, on the stack or as it last existed
    /// there (rule 608.2h), for its name.
    pub(crate) fn ability_known(&self, id: ObjectId) -> Option<&crate::stack::StackEntry> {
        self.ability_on_stack(id)
            .or_else(|| (self.left_stack.iter().rev()).find(|e| e.ability_id == Some(id)))
    }

    /// The one with this `ability_id`.
    pub(crate) fn ability_on_stack(&self, id: ObjectId) -> Option<&crate::stack::StackEntry> {
        self.abilities_on_stack().find(|e| e.ability_id == Some(id))
    }

    /// Rule 115: every legal target for `spec`, chosen by `chooser` for a
    /// spell or ability of `source` (for clients building a target picker).
    /// A fresh object id for an ability put on the stack (rule 113.2).
    pub(crate) fn new_stack_ability_id(&mut self) -> ObjectId {
        let id = ObjectId(self.next_object_id);
        self.next_object_id += 1;
        id
    }

    /// Rule 601.2c: whether `player` may choose `target` as they cast
    /// `card` (the spell `source`): "you can't choose [something] as this
    /// spell's target as you cast it" (`StaticAbility::CastTargetRestriction`)
    /// limits only the targets announced then.
    pub fn allowed_as_cast_target(
        &self,
        card: &CardDefinition,
        target: &Target,
        player: PlayerId,
        source: ObjectId,
    ) -> bool {
        let Target::Object(id) = target else {
            return true;
        };
        card.abilities.iter().all(|a| match a {
            Ability::Static(StaticAbility::CastTargetRestriction { allowed }) => {
                targets::object_matches(self, allowed, *id, Asker::new(player, Some(source)))
            }
            _ => true,
        })
    }

    /// Rule 601.2d: the total a divided `spec` divides, as it would be
    /// computed now for `controller`'s spell or ability of `source` (with
    /// the X on `source`, 601.2b), for clients building a target picker.
    pub fn divided_total(
        &self,
        spec: &TargetSpec,
        controller: PlayerId,
        source: Option<ObjectId>,
    ) -> Option<u32> {
        let total = spec.divided_total()?;
        let source = source.unwrap_or(ObjectId(u32::MAX));
        let mut ctx = ResolutionContext::new(controller, source);
        ctx.x = self.object(source).map_or(0, |o| o.x);
        Some(crate::engine::resolve::amount(self, &ctx, &total).max(0) as u32)
    }

    /// What a client asks targets for, by where `source` is: a spell unless
    /// it's a permanent, whose ability is the one waiting for its targets
    /// (rule 603.3d), or else an activated one.
    pub(crate) fn targeting_with(&self, source: Option<ObjectId>) -> TargetedBy {
        let of_permanent = source
            .and_then(|id| self.object(id))
            .is_none_or(|o| o.zone == Zone::Battlefield);
        match &self.pending {
            Some(Decision::TriggerTargets { .. }) => TargetedBy::TriggeredAbility,
            _ if of_permanent => TargetedBy::ActivatedAbility,
            _ => TargetedBy::Spell,
        }
    }

    /// The legal choices for `spec`, for a spell `source` when it isn't a
    /// permanent (a card being cast or a spell on the stack) and for an
    /// ability of `source` when it is; `legal_targets_for` says which.
    pub fn legal_targets(
        &self,
        spec: &TargetSpec,
        chooser: PlayerId,
        source: Option<ObjectId>,
    ) -> Vec<Target> {
        let by_what = self.targeting_with(source);
        self.legal_targets_for(spec, chooser, source, by_what)
    }

    /// Rule 601.2c: whether `targets` (one per spec in order, a divided
    /// spec's target listed once per unit) are legal together for `specs`
    /// of `chooser`'s spell or ability of `source`: each target legal given
    /// the ones chosen before it ("controlled by the same opponent"), and
    /// the relations between them ("controlled by different players", rule
    /// 115.3's "the same object only once per target"), as casting or
    /// activating checks them; for clients looking for a legal choice.
    pub fn targets_legal(
        &self,
        specs: &[TargetSpec],
        targets: &[Target],
        chooser: PlayerId,
        source: Option<ObjectId>,
    ) -> bool {
        let by_what = self.targeting_with(source);
        targets::validate_targets(self, specs, targets, chooser, source, by_what).is_ok()
    }

    /// The legal choices for `spec`, for a spell (`by_what`: `source` is
    /// the spell) or for an ability of `source` (rule 115.1: some effects
    /// restrict only one of them, "can't be the target of spells").
    pub fn legal_targets_for(
        &self,
        spec: &TargetSpec,
        chooser: PlayerId,
        source: Option<ObjectId>,
        by_what: TargetedBy,
    ) -> Vec<Target> {
        // Rule 601.2c: a spec described by an earlier target lists what
        // any choice of it allows.
        let by = Asker::new(chooser, source).choosing(ChosenTargets::NotYet);
        self.legal_targets_given(spec, by, by_what)
    }

    /// `legal_targets_for`, given the targets chosen before it (rule 601.2c:
    /// `Asker::targets`).
    pub(crate) fn legal_targets_given(
        &self,
        spec: &TargetSpec,
        by: Asker,
        by_what: TargetedBy,
    ) -> Vec<Target> {
        let _layers = self.layer_session();
        let players = self
            .players
            .iter()
            .map(|p| Target::Player(p.id))
            .filter(|t| targets::is_legal_target(self, spec, *t, by, by_what));
        let objects = self
            .objects
            .keys()
            .copied()
            .chain(self.abilities_on_stack().filter_map(|e| e.ability_id))
            .map(Target::Object)
            .filter(|t| targets::is_legal_target(self, spec, *t, by, by_what));
        players.chain(objects).collect()
    }

    /// Every object matching `filter` as seen by `chooser` for an ability of
    /// `source` (for clients offering cost choices, such as what to
    /// sacrifice for rule 118.8's additional costs). Unlike
    /// `legal_targets`, nothing about targeting (hexproof, shroud) applies.
    pub fn objects_matching(
        &self,
        filter: &crate::target::ObjectFilter,
        chooser: PlayerId,
        source: Option<ObjectId>,
    ) -> Vec<ObjectId> {
        let _layers = self.layer_session();
        self.objects
            .keys()
            .copied()
            .filter(|id| targets::object_matches(self, filter, *id, Asker::new(chooser, source)))
            .collect()
    }
}
