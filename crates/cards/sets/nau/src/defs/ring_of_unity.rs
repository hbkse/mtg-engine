use crate::helpers::*;
use crate::ids::RING_OF_UNITY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Ring of Unity: Artifacts you control have "{T}: Add {C}{C}."
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RING_OF_UNITY, "Ring of Unity", "{7}").with_ability(Ability::Static(
        StaticAbility::GrantAbility {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control(),
            ability: Box::new(tap_mana_ability(Effect::produce(ManaProduce::Fixed(vec![
                ManaType::Colorless,
                ManaType::Colorless,
            ])))),
        },
    ))
}
