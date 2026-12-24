use crate::ids::BURDEN_OF_PROOF;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Burden of Proof: Flash
// Enchant creature
// Enchanted creature gets +2/+2 as long as it's a Detective you control. Otherwise, it has base power and toughness 1/1 and can't block Detectives.
pub fn card() -> CardDefinition {
    let your_detective = || Condition::Matches {
        what: Objects::Attached,
        filter: ObjectFilter::creature().subtype("Detective").you_control(),
    };
    let otherwise = || Condition::Not(Box::new(your_detective()));
    CardDefinition::aura(
        BURDEN_OF_PROOF,
        "Burden of Proof",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::Static(StaticAbility::Conditional {
        condition: your_detective(),
        ability: Box::new(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        }),
    }))
    .with_ability(Ability::Static(StaticAbility::Conditional {
        condition: otherwise(),
        ability: Box::new(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached(),
            changes: CharacteristicChanges {
                set_base_pt: Some((1, 1)),
                ..Default::default()
            },
        }),
    }))
    .with_ability(Ability::Static(StaticAbility::Conditional {
        condition: otherwise(),
        ability: Box::new(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantBlockCreatures(
                ObjectFilter::creature().subtype("Detective"),
            ),
        }),
    }))
}
