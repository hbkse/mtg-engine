use crate::helpers::*;
use crate::ids::GHIRAPUR_ORRERY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Ghirapur Orrery: Each player may play an additional land on each of their turns.
// At the beginning of each player's upkeep, if that player has no cards in hand, that player draws three cards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GHIRAPUR_ORRERY, "Ghirapur Orrery", "{4}")
        // Rule 305.2.
        .with_ability(Ability::Static(StaticAbility::PlayersPlayAdditionalLand {
            who: Who::Any,
        }))
        // Rule 603.4: an intervening "if" about the player whose upkeep it is.
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: count(
                        ObjectFilter::card_in_hand().owned_by(ControllerFilter::TriggeringPlayer),
                    ),
                    n: 1,
                })),
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::Triggering,
                    count: Amount::Fixed(3),
                },
            )
            .with_text("At the beginning of each player's upkeep, if that player has no cards in hand, that player draws three cards."),
        )
}
