//! Class cards (rule 717): levels, level-up abilities and the abilities
//! each level adds.
//!
//! Rules implemented here:
//! - 205.3h: a Class is an enchantment with the subtype Class
//!   (`CardDefinition::class`); 717.3: its abilities before the first class
//!   level bar are ordinary abilities (`with_ability`).
//! - 717.2 / 717.2a / 107.16 / 107.16a: a class level bar, "[Cost]: Level
//!   N — [Abilities]" (`CardDefinition::class_level`), is a keyword ability
//!   standing for an activated ability "[Cost]: This Class's level becomes
//!   N. Activate only if this Class is level N−1 and
//!   only as a sorcery" (`Effect::ClassLevelBecomes`, 602.5d) and a static
//!   ability "As long as this Class is level N or greater, it has
//!   [abilities]" (611.3a: a static effect applying while its condition
//!   holds; layer 6, 613.1f).
//! - 717.2b: a level is a designation any permanent can have, kept if it
//!   stops being a Class and not copiable (`GameObject::class_level`, on
//!   the object and gone with it, 400.7); 717.2d: without one, a permanent
//!   is treated as level 1 (`Quantity::Level`).
//! - "When this Class becomes level N" triggers on its level becoming N
//!   (`Trigger::this_class_becomes_level`, `GameEvent::LevelBecame`).
//!
//! Everything is a builder over existing primitives: the engine only knows
//! the level designation, the effect setting it and the event it fires.

use crate::ability::{Ability, ActivatedAbility, Cost, StaticAbility, Trigger};
use crate::card::{CardDefinition, OracleId};
use crate::effect::{Amount, Condition, Effect, Objects, Quantity};
use crate::event::{EventFilter, EventKind, EventPredicate};
use crate::mana::ManaCost;
use crate::target::ObjectFilter;

/// "This Class's level", for conditions (rule 717.2d: 1 without a level).
fn this_level() -> Amount {
    Amount::Quantity {
        of: Objects::This,
        what: Quantity::Level,
    }
}

impl CardDefinition {
    /// An enchantment Class (rules 303.6, 205.3h), at level 1 until a level
    /// bar's ability raises it; its level bars are added with
    /// `class_level`, in order.
    pub fn class(oracle_id: OracleId, name: &str, cost: &str) -> Self {
        CardDefinition::enchantment(oracle_id, name, cost).with_subtypes(&["Class"])
    }

    /// A class level bar, "[cost]: Level N" followed by `abilities` (rule
    /// 717.2a): the level-up activated ability (its text is the bar's
    /// "[cost]: Level N") and, for each ability, "as long as this Class is
    /// level N or greater, it has [ability]" (a static ability directly, any
    /// other granted to the Class itself).
    pub fn class_level(mut self, level: u32, cost: &str, abilities: Vec<Ability>) -> Self {
        let mana = ManaCost::parse(cost).expect("a class level bar's mana cost");
        self = self.with_ability(Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            condition: Some(Condition::AmountEquals {
                amount: this_level(),
                n: level as i32 - 1,
            }),
            text: Some(format!("{cost}: Level {level}")),
            ..ActivatedAbility::new(
                vec![Cost::Mana(mana)],
                vec![],
                Effect::ClassLevelBecomes(level),
            )
        }));
        let at_level = Condition::AmountAtLeast {
            amount: this_level(),
            n: level as i32,
        };
        for ability in abilities {
            let st = match ability {
                Ability::Static(st) => st,
                other => StaticAbility::GrantAbility {
                    filter: ObjectFilter::attached_self(),
                    ability: Box::new(other),
                },
            };
            self = self.with_ability(Ability::as_long_as(at_level.clone(), st));
        }
        self
    }
}

impl Trigger {
    /// "When this Class becomes level N" (rule 717.2a: its level becomes N
    /// through its level bar's ability, or any effect).
    pub fn this_class_becomes_level(level: u32) -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::LevelBecame)
                .object(ObjectFilter::attached_self())
                .with(EventPredicate::AmountAtLeast(level as i32))
                .with(EventPredicate::AmountAtMost(level as i32)),
        )
    }
}

/// Rule 717.2a: whether this activated ability is a Class's level-up
/// ability ("[cost]: this Class's level becomes N"), for mana spendable only
/// "to gain a Class level" (106.6).
pub(crate) fn is_level_up(ability: &ActivatedAbility) -> bool {
    matches!(ability.effect, Effect::ClassLevelBecomes(_))
}
