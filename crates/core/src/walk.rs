//! A walk over everything a card's words are made of: abilities, effects,
//! filters, amounts, conditions and what they hold, however deep. `Walk` is
//! derived (`mtg-engine-derive`), so a new variant or field is walked, or
//! doesn't compile.
//!
//! A `Visitor` sees the parts it asks about (`#[walk(node = ...)]`), may
//! change them in place, and decides whether what's inside is walked.

use crate::ability::{
    Ability, ActivatedAbility, Restriction, StaticAbility, TriggeredAbility, Who,
};
use crate::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef, That};
use crate::event::EventPredicate;
use crate::name::Name;
use crate::target::{ControllerFilter, ObjectFilter, Predicate, TargetSpec};
use std::sync::Arc;

pub(crate) trait Walk {
    /// Shows `visitor` this and each part of it, outermost first.
    fn walk(&mut self, visitor: &mut dyn Visitor);
}

macro_rules! nodes {
    ($($name:ident: $node:ty),* $(,)?) => {
        /// Each method sees one kind of part, before what's inside it, and
        /// says whether that is walked too.
        pub(crate) trait Visitor {
            $(fn $name(&mut self, _: &mut $node) -> bool {
                true
            })*
        }
    };
}

nodes! {
    ability: Ability,
    static_ability: StaticAbility,
    triggered: TriggeredAbility,
    activated: ActivatedAbility,
    effect: Effect,
    target_spec: TargetSpec,
    filter: ObjectFilter,
    predicate: Predicate,
    event_predicate: EventPredicate,
    condition: Condition,
    amount: Amount,
    objects: Objects,
    player: PlayerRef,
    that: That,
    whose: ControllerFilter,
    who: Who,
    damage_to: DamageTo,
    restriction: Restriction,
}

macro_rules! nothing_inside {
    ($($plain:ty),* $(,)?) => {
        $(impl Walk for $plain {
            fn walk(&mut self, _: &mut dyn Visitor) {}
        })*
    };
}

nothing_inside!(
    bool,
    u8,
    u16,
    u32,
    u64,
    usize,
    i8,
    i16,
    i32,
    i64,
    String,
    &'static str,
    crate::name::Name,
    crate::subtypes::CreatureType
);

impl<T: Walk> Walk for Box<T> {
    fn walk(&mut self, visitor: &mut dyn Visitor) {
        (**self).walk(visitor);
    }
}

impl<T: Walk> Walk for Option<T> {
    fn walk(&mut self, visitor: &mut dyn Visitor) {
        if let Some(it) = self {
            it.walk(visitor);
        }
    }
}

impl<T: Walk> Walk for Vec<T> {
    fn walk(&mut self, visitor: &mut dyn Visitor) {
        for it in self {
            it.walk(visitor);
        }
    }
}

impl<T: Walk + Clone> Walk for crate::shared::Shared<T> {
    fn walk(&mut self, visitor: &mut dyn Visitor) {
        (**self).walk(visitor);
    }
}

impl<T: Walk + Clone> Walk for Arc<T> {
    fn walk(&mut self, visitor: &mut dyn Visitor) {
        Arc::make_mut(self).walk(visitor);
    }
}

impl<A: Walk, B: Walk> Walk for (A, B) {
    fn walk(&mut self, visitor: &mut dyn Visitor) {
        self.0.walk(visitor);
        self.1.walk(visitor);
    }
}

impl<A: Walk, B: Walk, C: Walk> Walk for (A, B, C) {
    fn walk(&mut self, visitor: &mut dyn Visitor) {
        self.0.walk(visitor);
        self.1.walk(visitor);
        self.2.walk(visitor);
    }
}

impl<T: Walk, const N: usize> Walk for [T; N] {
    fn walk(&mut self, visitor: &mut dyn Visitor) {
        for it in self {
            it.walk(visitor);
        }
    }
}

/// Shows `see` each amount in `it`, an operand of the arithmetic of another
/// after it.
pub(crate) fn each_amount(it: &mut dyn Walk, see: &mut dyn FnMut(&mut Amount)) {
    struct Each<'a>(&'a mut dyn FnMut(&mut Amount));
    impl Visitor for Each<'_> {
        fn amount(&mut self, a: &mut Amount) -> bool {
            (self.0)(a);
            true
        }
    }
    it.walk(&mut Each(see));
}

/// Shows `see` each predicate in `it`, those inside another after it.
pub(crate) fn each_predicate(it: &mut dyn Walk, see: &mut dyn FnMut(&mut Predicate)) {
    struct Each<'a>(&'a mut dyn FnMut(&mut Predicate));
    impl Visitor for Each<'_> {
        fn predicate(&mut self, p: &mut Predicate) -> bool {
            (self.0)(p);
            true
        }
    }
    it.walk(&mut Each(see));
}

/// Shows `see` each player reference in `it`.
pub(crate) fn each_player(it: &mut dyn Walk, see: &mut dyn FnMut(&mut PlayerRef)) {
    struct Each<'a>(&'a mut dyn FnMut(&mut PlayerRef));
    impl Visitor for Each<'_> {
        fn player(&mut self, p: &mut PlayerRef) -> bool {
            (self.0)(p);
            true
        }
    }
    it.walk(&mut Each(see));
}

/// Whether `effect` reads what the instruction of that name did
/// (`Objects::Called`, `That::Called`, `Amount::Called`, `Amount::ExcessNamed`).
pub(crate) fn reads_name(effect: &Effect, name: Name) -> bool {
    struct Reads(Name, bool);
    impl Visitor for Reads {
        fn objects(&mut self, o: &mut Objects) -> bool {
            self.1 |= *o == Objects::Called(self.0);
            true
        }
        fn that(&mut self, that: &mut That) -> bool {
            self.1 |= *that == That::Called(self.0);
            true
        }
        fn amount(&mut self, a: &mut Amount) -> bool {
            self.1 |= matches!(a, Amount::Called(n) | Amount::ExcessNamed(n) if *n == self.0);
            true
        }
    }
    let mut reads = Reads(name, false);
    effect.clone().walk(&mut reads);
    reads.1
}

/// Shows `see` each number that is the index of a target of the spell or
/// ability `it` belongs to (`Predicate::IsTarget`, `Objects::Target`, ...).
pub(crate) fn each_target_index(it: &mut dyn Walk, see: &mut dyn FnMut(&mut usize)) {
    struct Each<'a>(&'a mut dyn FnMut(&mut usize));
    impl Visitor for Each<'_> {
        fn target_spec(&mut self, spec: &mut TargetSpec) -> bool {
            for i in [
                &mut spec.different_controller_from,
                &mut spec.same_controller_as,
                &mut spec.same_zone_as,
                &mut spec.attached_to_target,
                &mut spec.different_from,
            ]
            .into_iter()
            .flatten()
            {
                (self.0)(i);
            }
            true
        }
        fn predicate(&mut self, p: &mut Predicate) -> bool {
            if let Predicate::IsTarget(i)
            | Predicate::SameNameAsTarget(i)
            | Predicate::SameNameAsSplicedOnto(i)
            | Predicate::AttachableBy(i) = p
            {
                (self.0)(i);
            }
            true
        }
        fn objects(&mut self, o: &mut Objects) -> bool {
            if let Objects::Target(i) | Objects::TargetAsChosen(i) = o {
                (self.0)(i);
            }
            true
        }
        fn player(&mut self, p: &mut PlayerRef) -> bool {
            if let PlayerRef::Target(i)
            | PlayerRef::ControllerOfTarget(i)
            | PlayerRef::OwnerOfTarget(i)
            | PlayerRef::TargetOrItsController(i)
            | PlayerRef::EachOtherThanTarget(i) = p
            {
                (self.0)(i);
            }
            true
        }
        fn whose(&mut self, c: &mut ControllerFilter) -> bool {
            if let ControllerFilter::TargetPlayer(i)
            | ControllerFilter::TargetPlayerOrController(i) = c
            {
                (self.0)(i);
            }
            true
        }
        fn who(&mut self, w: &mut Who) -> bool {
            if let Who::TargetPlayer(i) = w {
                (self.0)(i);
            }
            true
        }
    }
    it.walk(&mut Each(see));
}
