use crate::helpers::*;
use crate::ids::QUEST_FOR_THE_NIHIL_STONE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Quest for the Nihil Stone: Whenever an opponent discards a card, you may put a quest counter on this enchantment.
// At the beginning of each opponent's upkeep, if that player has no cards in hand and this enchantment has two or more quest counters on it, you may have that player lose 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        QUEST_FOR_THE_NIHIL_STONE,
        "Quest for the Nihil Stone",
        "{B}",
    )
    .with_ability(
        Ability::triggered(
            Trigger::discards(Who::Opponent),
            vec![],
            Effect::Optional {
                effect: Box::new(put_counters(Objects::This, named("quest"), 1)),
            },
        )
        .with_text("Whenever an opponent discards a card, you may put a quest counter on this enchantment."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::Upkeep, Who::Opponent),
            Condition::All(vec![
                Condition::AmountEquals {
                    amount: count(
                        ObjectFilter::card_in_hand().owned_by(ControllerFilter::TriggeringPlayer),
                    ),
                    n: 0,
                },
                Condition::AmountAtLeast {
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("quest")),
                    },
                    n: 2,
                },
            ]),
            vec![],
            // That player.
            Effect::Optional {
                effect: Box::new(lose(5, PlayerRef::Triggering)),
            },
        )
        .with_text("At the beginning of each opponent's upkeep, if that player has no cards in hand and this enchantment has two or more quest counters on it, you may have that player lose 5 life."),
    )
}
