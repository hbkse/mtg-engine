use crate::helpers::*;
use crate::ids::QUEST_FOR_RENEWAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Quest for Renewal: Whenever a creature you control becomes tapped, you may put a quest counter on this enchantment.
// As long as there are four or more quest counters on this enchantment, untap all creatures you control during each other player's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(QUEST_FOR_RENEWAL, "Quest for Renewal", "{1}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::becomes_tapped(creatures_you_control()),
                vec![],
                Effect::Optional {
                    effect: Box::new(put_counters(Objects::This, named("quest"), 1)),
                },
            )
            .with_text("Whenever a creature you control becomes tapped, you may put a quest counter on this enchantment."),
        )
        .with_ability(Ability::as_long_as(
            Condition::AmountAtLeast {
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(named("quest")),
                },
                n: 4,
            },
            StaticAbility::UntapDuringOtherPlayersUntapSteps {
                filter: creatures_you_control(),
            },
        ))
}
