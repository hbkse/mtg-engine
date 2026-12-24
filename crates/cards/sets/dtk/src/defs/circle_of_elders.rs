use crate::helpers::*;
use crate::ids::CIRCLE_OF_ELDERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

use mtg_engine_core::mana::ManaType;

// Circle of Elders: Vigilance
// Formidable — {T}: Add {C}{C}{C}. Activate only if creatures you control have total power 8 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CIRCLE_OF_ELDERS,
        "Circle of Elders",
        "{2}{G}{G}",
        &["Human", "Shaman"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::Activated(ActivatedAbility {
        mana_ability: true,
        condition: Some(Condition::AmountAtLeast {
            amount: Amount::Aggregate {
                over: Objects::Matching(creatures_you_control()),
                what: Aggregate::TotalPower,
            },
            n: 8,
        }),
        ..ActivatedAbility::new(
            vec![Cost::Tap],
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![
                ManaType::Colorless,
                ManaType::Colorless,
                ManaType::Colorless,
            ])),
        )
    }))
}
