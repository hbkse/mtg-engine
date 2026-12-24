use crate::ids::MASK_OF_INTOLERANCE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Mask of Intolerance: At the beginning of each player's upkeep, if there are four or more basic land types among lands that player controls, this artifact deals 3 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MASK_OF_INTOLERANCE, "Mask of Intolerance", "{2}").with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            // Their lands' basic land types are counted as domain's are
            // (205.3i).
            Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .triggering_player_controls(),
                    ),
                    what: Aggregate::BasicLandTypes,
                },
                n: 4,
            },
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Triggering),
                amount: Amount::Fixed(3),
            },
        )
        .with_text("At the beginning of each player's upkeep, if there are four or more basic land types among lands that player controls, this artifact deals 3 damage to that player."),
    )
}
