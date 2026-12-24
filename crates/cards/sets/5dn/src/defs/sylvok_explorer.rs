use crate::ids::SYLVOK_EXPLORER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::ActivatedAbility;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::target::ObjectFilter;

// Sylvok Explorer: {T}: Add one mana of any color that a land an opponent controls could produce.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYLVOK_EXPLORER,
        "Sylvok Explorer",
        "{1}{G}",
        &["Human", "Druid"],
        1,
        1,
    )
    .with_ability(Ability::Activated(ActivatedAbility {
        mana_ability: true,
        ..ActivatedAbility::new(
            vec![Cost::Tap],
            vec![],
            Effect::produce(ManaProduce::could_produce(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .opponent_controls(),
                true,
            )),
        )
    }))
}
