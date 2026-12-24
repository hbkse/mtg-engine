//! Forecast (rule 702.57): "Forecast — [activated ability]" is an
//! activated ability activated only from its owner's hand (702.57a), only
//! during its owner's upkeep step and only once each turn, revealing the
//! card as it's activated (702.57b).
//!
//! A builder over an activated ability: the reveal cost (`Cost::RevealThis`)
//! needs the card in hand, the condition is "your upkeep"
//! (`Condition::YourTurn` and `Condition::DuringStep(Upkeep)`), and
//! `once_per_turn` limits it to once each turn. Rule 702.57b keeps the card
//! revealed until the upkeep step ends; here it's revealed while the ability
//! is on the stack, which is within that upkeep and changes nothing in play.

use crate::ability::{Ability, ActivatedAbility, Cost};
use crate::effect::{Condition, Effect};
use crate::target::TargetSpec;
use crate::turn::Step;

impl Ability {
    /// "Forecast — [costs], Reveal this card from your hand: [effect]"
    /// (rules 702.57a-b); `text` is the whole line as printed.
    pub fn forecast(
        costs: Vec<Cost>,
        targets: Vec<TargetSpec>,
        effect: Effect,
        text: &str,
    ) -> Ability {
        let mut costs = costs;
        costs.push(Cost::RevealThis);
        Ability::Activated(ActivatedAbility {
            text: Some(text.to_string()),
            once_per_turn: true,
            condition: Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::DuringStep(Step::Upkeep),
            ])),
            ..ActivatedAbility::new(costs, targets, effect)
        })
    }
}
