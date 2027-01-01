//! The characteristics of objects (rules 109.3, 613) and amounts taken from them.

use super::{AbilitiesAsCast, AbilityList, GameState, ResolutionContext};
use crate::ability::Ability;
use crate::card::CardDefinition;
use crate::effect::Amount;
use crate::ids::{ObjectId, PlayerId};
use crate::object::GameObject;
use crate::zone::Zone;
use std::sync::Arc;

impl GameState {
    // ----- current characteristics (rule 613) --------------------------

    /// Rules 202.3 / 202.3e: the mana value of an object that exists now,
    /// the X chosen for a spell on the stack counted.
    pub(crate) fn mana_value(&self, id: ObjectId) -> Option<u32> {
        let card = self.characteristics_arc(id)?;
        Some(self.object(id)?.mana_value_as(&card))
    }

    /// Current power of a creature (rule 208.3: a noncreature has none;
    /// 208.3a: effects on a noncreature's power and toughness exist all the
    /// same and show once it's a creature, as does a Vehicle's printed
    /// power and toughness, 301.7a-b):
    /// its characteristics after layer 7 (rules 613.1g, 613.4).
    /// Rules 208.5 / 208.2b: a creature with no value for its power (a "*"
    /// set only as it enters, while it's elsewhere) has power 0.
    /// Rule 208.3: a noncreature object that isn't on the battlefield has
    /// the power and toughness printed on it, if any (a Vehicle spell or
    /// card).
    pub fn power(&self, id: ObjectId) -> Option<i32> {
        let c = self.characteristics_arc(id)?;
        if c.is_creature() {
            return Some(c.power.unwrap_or(0));
        }
        c.power
            .filter(|_| self.object(id).is_none_or(|o| o.zone != Zone::Battlefield))
    }

    /// Current toughness of a creature (0 if it has no value, rule 208.5),
    /// or of a noncreature that isn't on the battlefield (208.3).
    pub fn toughness(&self, id: ObjectId) -> Option<i32> {
        let c = self.characteristics_arc(id)?;
        if c.is_creature() {
            return Some(c.toughness.unwrap_or(0));
        }
        c.toughness
            .filter(|_| self.object(id).is_none_or(|o| o.zone != Zone::Battlefield))
    }

    /// Rules 208.4 / 208.4b: a creature's base power: its power after
    /// characteristic-defining abilities and effects that set it (layers
    /// 7a-b), ignoring counters and effects that only modify it.
    pub fn base_power(&self, id: ObjectId) -> Option<i32> {
        if !self.characteristics_arc(id)?.is_creature() {
            return None;
        }
        Some(crate::layers::base_power(self, id).unwrap_or(0))
    }

    /// Rules 208.4 / 208.4b: a creature's base toughness, as `base_power`.
    pub fn base_toughness(&self, id: ObjectId) -> Option<i32> {
        if !self.characteristics_arc(id)?.is_creature() {
            return None;
        }
        Some(crate::layers::base_toughness(self, id).unwrap_or(0))
    }

    /// The abilities the card `id` would have as `player` casts it: its
    /// current ones and those "[spells] you cast have ..." statics give it
    /// (rule 610.5), e.g. a granted casualty.
    pub fn abilities_as_cast(&self, id: ObjectId, player: PlayerId) -> AbilitiesAsCast {
        let Some(def) = self.characteristics_arc(id) else {
            return AbilitiesAsCast::Own(AbilityList::default());
        };
        crate::engine::casting::abilities_as_cast(self, &def, id, player)
    }

    /// All abilities an object currently has: printed (113.3), granted by
    /// resolved effects and by static abilities (layer 6, 613.1f), minus
    /// those removed.
    pub fn abilities_of(&self, id: ObjectId) -> Vec<Ability> {
        self.ability_list(id).to_vec()
    }

    /// [`abilities_of`](Self::abilities_of), shared instead of copied: the
    /// current characteristics, read as the list of abilities.
    pub fn ability_list(&self, id: ObjectId) -> AbilityList {
        AbilityList(self.characteristics_arc(id))
    }

    /// Rule 113.7a: what the abilities of `source` have done is noted on it
    /// or, once that permanent has left the battlefield this turn, on its
    /// last known information (`resolve::source_to_note_on`).
    pub(crate) fn noted_on(&self, source: ObjectId) -> Option<&GameObject> {
        let object = self.object(source);
        if !object.is_some_and(|o| o.is_on_battlefield())
            && let Some(was) = self.last_known.get(&source)
        {
            return Some(was);
        }
        object
    }

    /// Which ability the one numbered `index` now among the object's is,
    /// whatever else it gains or loses ([`crate::object::AbilityIdentity`]).
    pub(crate) fn ability_identity(
        &self,
        id: ObjectId,
        index: usize,
    ) -> crate::object::AbilityIdentity {
        crate::layers::identity(self, id, index)
            .unwrap_or(crate::object::AbilityIdentity::Index(index))
    }

    /// Rule 613: the object's current characteristics: its copiable values
    /// with every continuous effect applied through the layer system
    /// (`crate::layers`). Rule 613.5: nothing is stored; the layers are
    /// applied afresh whenever characteristics are asked for, so changes
    /// are instantaneous. Power and toughness are the final values.
    pub fn characteristics(&self, id: ObjectId) -> Option<CardDefinition> {
        self.characteristics_arc(id).map(Arc::unwrap_or_clone)
    }

    /// `characteristics`, shared rather than copied: what code that only
    /// reads them should use (it's much cheaper).
    pub fn characteristics_arc(&self, id: ObjectId) -> Option<Arc<CardDefinition>> {
        crate::layers::characteristics(self, id)
    }

    /// Runs `f` with the layer system's results memoized for this state
    /// (for code asking about many objects at once).
    pub fn with_layers<R>(&self, f: impl FnOnce() -> R) -> R {
        crate::layers::with_session(self, f)
    }

    /// How many times this thread has worked out an object's
    /// characteristics through the layers (rule 613), memoized results
    /// aside: for tests that bound the layer system's work.
    #[doc(hidden)]
    pub fn layer_computations() -> u64 {
        crate::layers::computations()
    }

    /// Keeps the layer system's results memoized for this state while the
    /// returned guard lives: `let _layers = s.layer_session();` at the top
    /// of a function that only reads `s` and asks about many objects.
    pub(crate) fn layer_session(&self) -> crate::layers::SessionScope<'_> {
        crate::layers::session(self)
    }

    /// Evaluates an amount that doesn't depend on targets, for `player`
    /// ("you") and `source` ("this"). `Amount::X` is the X the source was
    /// cast with (rule 107.3, "enters with X counters").
    pub fn evaluate_amount(
        &self,
        amount: &Amount,
        player: PlayerId,
        source: Option<ObjectId>,
    ) -> i32 {
        self.evaluate_amount_affecting(amount, player, source, None)
    }

    /// `evaluate_amount` for a static ability's effect on the object
    /// `affected` ("its", `Objects::Affected`: rules 611.3a, 613.4c).
    pub(crate) fn evaluate_amount_affecting(
        &self,
        amount: &Amount,
        player: PlayerId,
        source: Option<ObjectId>,
        affected: Option<ObjectId>,
    ) -> i32 {
        let mut ctx = ResolutionContext::new(player, source.unwrap_or(ObjectId(u32::MAX)));
        ctx.x = source
            .and_then(|id| self.object(id))
            .map(|o| o.x)
            .unwrap_or(0);
        ctx.affected = affected;
        crate::engine::resolve::amount(self, &ctx, amount)
    }

    /// `amount` for an effect of the object `id`'s own static ability on
    /// it, which reads the object as it is: a card in a graveyard has no
    /// memory of the choices made for the permanent it was (rules 400.7,
    /// 604.3).
    pub(crate) fn evaluate_own_amount(&self, amount: &Amount, id: ObjectId) -> i32 {
        let Some(o) = self.object(id) else { return 0 };
        let mut ctx = ResolutionContext::new(o.controller, id);
        ctx.x = o.x;
        ctx.affected = Some(id);
        ctx.source_as_it_is = true;
        crate::engine::resolve::amount(self, &ctx, amount)
    }
}
