use crate::helpers::*;
use crate::ids::KUMENAS_SPEAKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kumena's Speaker: This creature gets +1/+1 as long as you control another Merfolk or an Island.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KUMENAS_SPEAKER,
        "Kumena's Speaker",
        "{G}",
        &["Merfolk", "Shaman"],
        1,
        1,
    )
    .with_ability(self_static(
        Condition::Any(vec![
            you_control_one(
                ObjectFilter::permanent()
                    .subtype("Merfolk")
                    .you_control()
                    .other(),
            ),
            you_control_one(ObjectFilter::permanent().subtype("Island").you_control()),
        ]),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
}
