use crate::helpers::*;
use crate::ids::CHROME_STEED;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Chrome Steed: Metalcraft — This creature gets +2/+2 as long as you control three or more artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHROME_STEED, "Chrome Steed", "{4}", &["Horse"], 2, 2)
        .also_type(CardType::Artifact)
        .with_ability(self_static(
            metalcraft(),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
        ))
}
