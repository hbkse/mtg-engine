use crate::helpers::*;
use crate::ids::MANA_ECHOES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Mana Echoes: Whenever a creature enters, you may add an amount of {C} equal to the number of creatures you control that share a creature type with it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MANA_ECHOES, "Mana Echoes", "{2}{R}{R}").with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature()),
            vec![],
            may(Effect::produce(ManaProduce::Per {
                mana: ManaType::Colorless,
                filter: creatures_you_control().shares(
                    SharedQuality::CreatureType,
                    ObjectFilter::permanent().among(Objects::Triggering),
                ),
            })),
        )
        .with_text("Whenever a creature enters, you may add an amount of {C} equal to the number of creatures you control that share a creature type with it."),
    )
}
