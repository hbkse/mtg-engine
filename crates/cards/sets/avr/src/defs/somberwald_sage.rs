use crate::helpers::*;
use crate::ids::SOMBERWALD_SAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Somberwald Sage: {T}: Add three mana of any one color. Spend this mana only to cast creature spells.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOMBERWALD_SAGE,
        "Somberwald Sage",
        "{2}{G}",
        &["Human", "Druid"],
        0,
        1,
    )
    .with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: all_colors(),
                count: 3,
            },
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().with_type(CardType::Creature)),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        },
    ))
}
