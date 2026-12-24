//! Level up (keyword ability 702.87) and leveler cards (rule 711).
//!
//! Rule 702.87a: "Level up [cost]" means "[Cost]: Put a level counter on
//! this permanent. Activate only as a sorcery." 711.2: each level symbol is
//! a static ability: 711.2a "{LEVEL N1-N2} [Abilities] [P/T]" means "As
//! long as this creature has at least N1 level counters on it, but no more
//! than N2, it has base power and toughness [P/T] and has [abilities]";
//! 711.2b "{LEVEL N3+}" has no upper bound (107.8a-b say the same). 711.4: the level up ability is
//! there at every level. 711.5 / 711.6: below the first band, and in every
//! zone but the battlefield, the card has its printed (uppermost) P/T.
//!
//! How it's built: compositions. [`Ability::level_up`] is a sorcery-speed
//! activated ability putting a `level` counter on its source, marked
//! `ActivatedAbility::level_up` (`KeywordAbility::LevelUp`: "each creature
//! you control with level up", `with_keyword_ability`). [`CardDefinition::level_band`] is a static
//! ability under a condition on the number of level counters, setting base
//! power and toughness (layer 7b, 613.4b) and granting the band's
//! abilities (layer 6); the card's printed P/T is the uppermost box.
//! Rule 702.87c: a Class's class level is not a level: bands read only
//! level counters.

use crate::ability::{Ability, ActivatedAbility, Cost, StaticAbility};
use crate::card::CardDefinition;
use crate::effect::{Amount, CharacteristicChanges, Condition, Effect, Objects, Quantity};
use crate::mana::ManaCost;
use crate::object::CounterKind;
use crate::target::ObjectFilter;

/// Rule 702.87a: the level counter.
pub fn level() -> CounterKind {
    CounterKind::Named("level".into())
}

impl Ability {
    /// "Level up [cost]" (rule 702.87a), with its text and reminder.
    pub fn level_up(cost: &str) -> Ability {
        let mana = ManaCost::parse(cost).expect("bad level up cost");
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            level_up: true,
            ..ActivatedAbility::new(
                vec![Cost::Mana(mana)],
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: level(),
                    count: Amount::Fixed(1),
                },
            )
        })
        .with_text(&format!(
            "Level up {cost} ({cost}: Put a level counter on this. Level up only as a sorcery.)"
        ))
    }
}

impl CardDefinition {
    /// A level symbol (rule 711.2): "{LEVEL min-max}" (or "{LEVEL min+}"
    /// with `max` `None`) with its base power and toughness and abilities.
    pub fn level_band(
        self,
        min: u32,
        max: Option<u32>,
        power: i32,
        toughness: i32,
        abilities: Vec<Ability>,
    ) -> Self {
        let levels = || Amount::Quantity {
            of: Objects::This,
            what: Quantity::Counters(level()),
        };
        let mut conditions = vec![Condition::AmountAtLeast {
            amount: levels(),
            n: min as i32,
        }];
        if let Some(max) = max {
            conditions.push(Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: levels(),
                n: max as i32 + 1,
            })));
        }
        self.with_ability(Ability::as_long_as(
            Condition::All(conditions),
            StaticAbility::SetCharacteristics {
                filter: ObjectFilter::attached_self(),
                changes: CharacteristicChanges {
                    set_base_pt: Some((power, toughness)),
                    add_abilities: abilities,
                    ..Default::default()
                },
            },
        ))
    }
}
