use crate::helpers::*;
use crate::ids::SHRIEKING_AFFLICTION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Shrieking Affliction: At the beginning of each opponent's upkeep, if that player has one or fewer cards in hand, they lose 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SHRIEKING_AFFLICTION, "Shrieking Affliction", "{B}").with_ability(
        // Rule 603.4: an intervening "if" about the player whose upkeep it is.
        Ability::triggered_if(
            Trigger::step_begins(Step::Upkeep, Who::Opponent),
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: count(
                    ObjectFilter::card_in_hand().owned_by(ControllerFilter::TriggeringPlayer),
                ),
                n: 2,
            })),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::Triggering,
                amount: Amount::Fixed(3),
            },
        )
        .with_text("At the beginning of each opponent's upkeep, if that player has one or fewer cards in hand, they lose 3 life."),
    )
}
