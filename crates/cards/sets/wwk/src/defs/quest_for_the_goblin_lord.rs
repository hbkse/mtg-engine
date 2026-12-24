use crate::helpers::*;
use crate::ids::QUEST_FOR_THE_GOBLIN_LORD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Quest for the Goblin Lord: Whenever a Goblin you control enters, you may put a quest counter on this enchantment.
// As long as this enchantment has five or more quest counters on it, creatures you control get +2/+0.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        QUEST_FOR_THE_GOBLIN_LORD,
        "Quest for the Goblin Lord",
        "{R}",
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().subtype("Goblin").you_control()),
            vec![],
            Effect::Optional {
                effect: Box::new(put_counters(Objects::This, named("quest"), 1)),
            },
        )
        .with_text("Whenever a Goblin you control enters, you may put a quest counter on this enchantment."),
    )
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Counters(named("quest")),
            },
            n: 5,
        },
        StaticAbility::ModifyPowerToughness {
            filter: creatures_you_control(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        },
    ))
}
