use crate::helpers::*;
use crate::ids::SACHI_DAUGHTER_OF_SESHIRO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Sachi, Daughter of Seshiro: Other Snake creatures you control get +0/+1.
// Shamans you control have "{T}: Add {G}{G}."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SACHI_DAUGHTER_OF_SESHIRO,
        "Sachi, Daughter of Seshiro",
        "{2}{G}{G}",
        &["Snake", "Shaman"],
        1,
        3,
    )
    .legendary()
    .with_ability(Ability::anthem(
        creatures_you_control().subtype("Snake").other(),
        0,
        1,
    ))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().subtype("Shaman").you_control(),
        ability: Box::new(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Green, ManaType::Green])),
        )),
    }))
}
