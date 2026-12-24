use crate::helpers::*;
use crate::ids::TRIUMPH_OF_CRUELTY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Triumph of Cruelty: At the beginning of your upkeep, target opponent discards a card if you control the creature with the greatest power or tied for the greatest power.
pub fn card() -> CardDefinition {
    let power = |filter: ObjectFilter| Amount::Aggregate {
        over: Objects::Matching(filter),
        what: Aggregate::GreatestPower,
    };
    CardDefinition::enchantment(TRIUMPH_OF_CRUELTY, "Triumph of Cruelty", "{2}{B}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![TargetSpec::opponent()],
            Effect::when(
                Condition::All(vec![
                    control_at_least(ObjectFilter::creature().you_control(), 1),
                    Condition::AmountAtLeast {
                        amount: Amount::Minus(
                            Box::new(power(creatures_you_control())),
                            Box::new(power(ObjectFilter::creature())),
                        ),
                        n: 0,
                    },
                ]),
                Effect::Discard {
                    player: PlayerRef::Target(0),
                    count: Some(Amount::Fixed(1)),
                },
            ),
        )
        .with_text("At the beginning of your upkeep, target opponent discards a card if you control the creature with the greatest power or tied for the greatest power."),
    )
}
