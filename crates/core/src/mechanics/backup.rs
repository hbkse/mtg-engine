//! Backup (keyword ability 702.165).
//!
//! How it's built: `CardDefinition::with_backup(n, below)` writes the
//! backup triggered ability and then the abilities printed below it
//! (702.165a: "When this creature enters, put N +1/+1 counters on target
//! creature. If that's another creature, it also gains the non-backup
//! abilities of this creature printed below this one until end of turn").
//! The granted abilities are fixed in the definition, so only printed
//! abilities are granted, never ones the creature gained (702.165c), and
//! losing abilities after the trigger is put on the stack changes nothing
//! (702.165d); a copy keeps the order of the abilities (702.165b) since it
//! copies the whole ability. The ability is marked
//! (`TriggeredAbility::backup`), carried onto its stack entry and its copies,
//! so what it targets "becomes the target of a backup ability"
//! (`EventPredicate::BackupAbility`).

use crate::ability::{Ability, Trigger};
use crate::card::CardDefinition;
use crate::effect::{Amount, Condition, Effect, Objects};
use crate::object::CounterKind;
use crate::target::{ObjectFilter, TargetSpec};

impl Ability {
    /// "Backup N" (rule 702.165a), granting `below` (the abilities printed
    /// below it on the card) to another creature it targets.
    pub fn backup(n: u32, below: &[Ability]) -> Ability {
        let gains = below
            .iter()
            .cloned()
            .map(|a| Effect::gain_ability(Objects::Target(0), a))
            .collect();
        let mut ability = Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature())],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(n as i32),
                },
                // "If that's another creature, it also gains ...".
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::creature().other(),
                    },
                    Effect::seq(gains),
                ),
            ]),
        )
        .with_text(&format!("Backup {n}"));
        if let Ability::Triggered(t) = &mut ability {
            t.backup = true;
        }
        ability
    }
}

impl CardDefinition {
    /// "Backup N" followed by the abilities printed below it (rule
    /// 702.165a): the backup ability, then each of `below`, on this card.
    pub fn with_backup(self, n: u32, below: Vec<Ability>) -> Self {
        let card = self.with_ability(Ability::backup(n, &below));
        below.into_iter().fold(card, |card, a| card.with_ability(a))
    }
}
