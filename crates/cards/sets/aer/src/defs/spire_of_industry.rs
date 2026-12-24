use crate::helpers::*;
use crate::ids::SPIRE_OF_INDUSTRY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Spire of Industry: {T}: Add {C}.
// {T}, Pay 1 life: Add one mana of any color. Activate only if you control an artifact.
pub fn card() -> CardDefinition {
    CardDefinition::land(SPIRE_OF_INDUSTRY, "Spire of Industry")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            condition: Some(control_at_least(
                ObjectFilter::permanent().with_type(CardType::Artifact),
                1,
            )),
            ..ActivatedAbility::new(
                vec![Cost::Tap, Cost::PayLife(1)],
                vec![],
                Effect::produce(ManaProduce::Choice {
                    options: all_colors(),
                    count: 1,
                }),
            )
        }))
}
