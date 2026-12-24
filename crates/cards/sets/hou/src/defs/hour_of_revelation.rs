use crate::helpers::*;
use crate::ids::HOUR_OF_REVELATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Hour of Revelation: This spell costs {3} less to cast if there are ten or more nonland permanents on the battlefield.
// Destroy all nonland permanents.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HOUR_OF_REVELATION, "Hour of Revelation", "{3}{W}{W}{W}")
        // Rule 118.7a.
        .with_ability(Ability::CostsLessBy(Amount::IfElse {
            condition: Box::new(Condition::AmountAtLeast {
                amount: count(nonland_permanent()),
                n: 10,
            }),
            then: Box::new(Amount::Fixed(3)),
            otherwise: Box::new(Amount::Fixed(0)),
        }))
        .spell(
            vec![],
            Effect::Destroy(Objects::Matching(nonland_permanent())),
        )
}
