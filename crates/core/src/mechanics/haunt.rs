//! Haunt (keyword ability 702.55).
//!
//! Rule 702.55a: haunt is a triggered ability. On a permanent: "When this
//! permanent is put into a graveyard from the battlefield, exile it
//! haunting target creature." On an instant or sorcery: "When this spell
//! is put into a graveyard during its resolution, exile it haunting target
//! creature." 702.55b: the exiled card haunts the object that ability
//! targeted, whether or not it's still a creature. 702.55c: triggered
//! abilities of haunt cards that refer to the haunted creature can trigger
//! in exile.
//!
//! How it's built:
//! - [`Ability::haunt`] (the permanent's form) is a dies trigger, and
//!   [`Ability::haunt_spell`] a trigger that works in the graveyard on the
//!   card's own move there from the stack as it finished resolving
//!   (`EventPredicate::Resolved`, 608.2n: not when it's countered). Both
//!   end in `Effect::ExileHaunting`, which records the haunted object on
//!   the exiled card (`GameObject::haunting`; a new object has none, 400.7).
//!   An illegal target means the ability doesn't resolve (608.2b): the card
//!   stays in the graveyard.
//! - "When the creature it haunts dies" is [`Ability::when_haunted_dies`],
//!   a trigger that works in exile (702.55c) on the death of the object
//!   `SourceRelation::HauntedByIt` names, judged as it last existed.
//! - "When this creature enters or the creature it haunts dies" is one
//!   ability that triggers in two zones:
//!   [`CardDefinition::when_enters_or_haunted_dies`] adds it as two
//!   triggered abilities with the same text, one working on the
//!   battlefield and one in exile.

use crate::ability::{Ability, Trigger};
use crate::card::CardDefinition;
use crate::effect::{Effect, Objects};
use crate::event::{EventFilter, EventKind, EventPredicate};
use crate::target::{FilterZone, ObjectFilter, TargetSpec};

/// Rule 702.55a: "exile it haunting target creature".
fn exile_haunting() -> Effect {
    Effect::ExileHaunting {
        what: Objects::This,
        haunted: Objects::Target(0),
    }
}

impl Ability {
    /// Haunt on a permanent (rule 702.55a): "When this creature dies, exile
    /// it haunting target creature."
    pub fn haunt() -> Ability {
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::creature()],
            exile_haunting(),
        )
        .with_text("Haunt (When this creature dies, exile it haunting target creature.)")
    }

    /// Haunt on an instant or sorcery (rule 702.55a): "When this spell card
    /// is put into a graveyard after resolving, exile it haunting target
    /// creature."
    pub fn haunt_spell() -> Ability {
        Ability::triggered_from_graveyard(
            Trigger::On(
                EventFilter::new(EventKind::ZoneChange)
                    .object(ObjectFilter::in_zone(FilterZone::Any).this())
                    .from(FilterZone::Stack)
                    .to(FilterZone::Graveyard)
                    .with(EventPredicate::Resolved),
            ),
            None,
            vec![TargetSpec::creature()],
            exile_haunting(),
        )
        .with_text("Haunt (When this spell card is put into a graveyard after resolving, exile it haunting target creature.)")
    }

    /// "When the creature it haunts dies, [effect]" (rules 702.55b-c): it
    /// works in exile; the haunted creature is `Objects::Triggering`.
    pub fn when_haunted_dies(targets: Vec<TargetSpec>, effect: Effect) -> Ability {
        Ability::triggered_in_exile(Trigger::dies(haunted()), None, targets, effect)
    }
}

/// Rule 702.55b: "the creature it haunts", whatever it is now.
fn haunted() -> ObjectFilter {
    ObjectFilter::in_zone(FilterZone::Any).haunted_by_source()
}

impl CardDefinition {
    /// "When this creature enters or the creature it haunts dies,
    /// [effect]" (rules 603.6a, 702.55c): the ability as two triggered
    /// abilities with the same text, one working on the battlefield, one
    /// in exile.
    pub fn when_enters_or_haunted_dies(
        self,
        targets: Vec<TargetSpec>,
        effect: Effect,
        text: &str,
    ) -> Self {
        self.with_ability(
            Ability::triggered(Trigger::this_enters(), targets.clone(), effect.clone())
                .with_text(text),
        )
        .with_ability(Ability::when_haunted_dies(targets, effect).with_text(text))
    }
}
