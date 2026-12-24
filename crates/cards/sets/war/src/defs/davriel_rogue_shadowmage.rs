use crate::helpers::*;
use crate::ids::DAVRIEL_ROGUE_SHADOWMAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Davriel, Rogue Shadowmage: At the beginning of each opponent's upkeep, if that player has one or fewer cards in hand, Davriel deals 2 damage to them.
// −1: Target player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(DAVRIEL_ROGUE_SHADOWMAGE, "Davriel, Rogue Shadowmage", "{2}{B}", "Davriel", 3).legendary()
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::Upkeep, Who::Opponent),
                Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: count(
                        ObjectFilter::card_in_hand().owned_by(ControllerFilter::TriggeringPlayer),
                    ),
                    n: 2,
                })),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: Amount::Fixed(2),
                },
            )
            .with_text("At the beginning of each opponent's upkeep, if that player has one or fewer cards in hand, Davriel deals 2 damage to them."),
        )
        .with_ability(
            Ability::loyalty(
                -1,
                vec![TargetSpec::player()],
                discard_for(1, PlayerRef::Target(0)),
            )
            .with_text("−1: Target player discards a card."),
        )
}
