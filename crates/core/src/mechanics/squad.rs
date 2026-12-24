//! Squad (rule 702.157): "Squad [cost]" means "As an additional cost to cast
//! this spell, you may pay [cost] any number of times" and "When this creature
//! enters, if its squad cost was paid, create a token that's a copy of it for
//! each time its squad cost was paid" (702.157a).
//!
//! The first is the keyword, `Ability::Squad`: one of the costs of
//! `mechanics::repeatable_cost`, chosen, paid and counted there. The second
//! is a triggered ability [`CardDefinition::squad`] adds, which counts the
//! payments of its own instance (702.157b). The tokens have squad too, but it
//! wasn't paid for them; a copy of the spell paid what the spell did (707.10).

use crate::ability::{Ability, CopyExceptions, Cost, Trigger};
use crate::card::CardDefinition;
use crate::effect::{Amount, Condition, Effect, Objects, Quantity};
use crate::mana::ManaCost;

impl CardDefinition {
    /// "Squad [mana cost]" (rule 702.157a): the keyword and its triggered
    /// ability.
    pub fn squad(self, cost: &str) -> CardDefinition {
        let mana = ManaCost::parse(cost).expect("bad squad cost");
        self.squad_with(vec![Cost::Mana(mana)], cost)
    }

    /// "Squad—[costs]" (rule 702.157a); `words` is the cost as printed.
    pub fn squad_with(self, costs: Vec<Cost>, words: &str) -> CardDefinition {
        let instance = crate::mechanics::repeatable_cost::instances(&self).len();
        let times = Amount::Quantity {
            of: Objects::This,
            what: Quantity::TimesPaid(instance),
        };
        let dash = if words.starts_with('{') && !words.contains(' ') {
            " "
        } else {
            "—"
        };
        let reminder = format!(
            "Squad{dash}{words} (As an additional cost to cast this spell, you may pay its squad cost any number of times. When this creature enters, create that many tokens that are copies of it.)"
        );
        self.with_ability(Ability::Squad(costs)).with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::AmountAtLeast {
                    amount: times.clone(),
                    n: 1,
                },
                vec![],
                Effect::CreateTokenCopies {
                    attached_to: None,
                    of: Objects::This,
                    count: times,
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: CopyExceptions::default(),
                    tapped: false,
                },
            )
            .with_text(&reminder),
        )
    }
}
