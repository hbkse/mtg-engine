use crate::ids::LUMEN_CLASS_FRIGATE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Lumen-Class Frigate: Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 12+.)
// 2+ | Other creatures you control get +1/+1.
// 12+ | Flying, lifelink
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LUMEN_CLASS_FRIGATE, "Lumen-Class Frigate", "{1}{W}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(3, 5)
        .with_ability(Ability::station())
        .station_symbol(
            2,
            vec![Ability::Static(StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::creature().you_control().other(),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            })],
            false,
        )
        .station_symbol(
            12,
            vec![
                Ability::Keyword(Keyword::Flying),
                Ability::Keyword(Keyword::Lifelink),
            ],
            true,
        )
}
