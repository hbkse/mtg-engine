use crate::helpers::*;
use crate::ids::TEMPLE_OF_THE_FALSE_GOD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Temple of the False God: {T}: Add {C}{C}. Activate only if you control five or more lands.
pub fn card() -> CardDefinition {
    CardDefinition::land(TEMPLE_OF_THE_FALSE_GOD, "Temple of the False God").with_ability(
        Ability::Activated(ActivatedAbility {
            mana_ability: true,
            condition: Some(control_at_least(
                ObjectFilter::permanent().with_type(CardType::Land),
                5,
            )),
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::produce(ManaProduce::Fixed(vec![
                    ManaType::Colorless,
                    ManaType::Colorless,
                ])),
            )
        }),
    )
}
