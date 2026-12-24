use crate::helpers::*;
use crate::ids::U_S_S_DEFIANT_TOUGH_LITTLE_SHIP;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// U.S.S. Defiant, Tough Little Ship: When U.S.S. Defiant enters, destroy up to one target artifact or enchantment.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 5+.)
// 5+ | Flying, hexproof
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        U_S_S_DEFIANT_TOUGH_LITTLE_SHIP,
        "U.S.S. Defiant, Tough Little Ship",
        "{6}",
    )
    .legendary()
    .with_subtypes(&["Spacecraft"])
    .with_pt(7, 4)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(artifact_or_enchantment()).optional()],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When U.S.S. Defiant enters, destroy up to one target artifact or enchantment."),
    )
    .with_ability(Ability::station())
    .station_symbol(
        5,
        vec![
            Ability::Keyword(Keyword::Flying),
            Ability::Keyword(Keyword::Hexproof),
        ],
        true,
    )
}
