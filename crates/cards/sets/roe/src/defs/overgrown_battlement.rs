use crate::helpers::*;
use crate::ids::OVERGROWN_BATTLEMENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;

// Overgrown Battlement: Defender
// {T}: Add {G} for each creature you control with defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OVERGROWN_BATTLEMENT,
        "Overgrown Battlement",
        "{1}{G}",
        &["Wall"],
        0,
        4,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(tap_mana_ability(Effect::produce(ManaProduce::Per {
        mana: ManaType::Green,
        filter: creatures_you_control().with_keyword(Keyword::Defender),
    })))
}
