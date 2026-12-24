use crate::ids::NAGA_VITALIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Naga Vitalist: {T}: Add one mana of any type that a land you control could produce.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NAGA_VITALIST,
        "Naga Vitalist",
        "{1}{G}",
        &["Snake", "Druid"],
        1,
        2,
    )
    .with_ability(Ability::Activated(ActivatedAbility {
        mana_ability: true,
        ..ActivatedAbility::new(
            vec![Cost::Tap],
            vec![],
            Effect::produce(ManaProduce::could_produce(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
                false,
            )),
        )
    }))
}
