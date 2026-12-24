use crate::helpers::*;
use crate::ids::EZURIS_BRIGADE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ezuri's Brigade: Metalcraft — As long as you control three or more artifacts, this creature gets +4/+4 and has trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EZURIS_BRIGADE,
        "Ezuri's Brigade",
        "{2}{G}{G}",
        &["Elf", "Warrior"],
        4,
        4,
    )
    .with_ability(self_static(
        metalcraft(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(4),
            toughness: Amount::Fixed(4),
        },
    ))
    .with_ability(self_static(
        metalcraft(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Trample)),
        },
    ))
}
