use crate::ids::GRASSLAND_CRUSADER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Grassland Crusader: {T}: Target Elf or Soldier creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRASSLAND_CRUSADER,
        "Grassland Crusader",
        "{5}{W}",
        &["Human", "Cleric", "Soldier"],
        2,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().subtype("Elf").subtype("Soldier"),
            )],
            Effect::pump(0, 2, 2),
        )
        .with_text("{T}: Target Elf or Soldier creature gets +2/+2 until end of turn."),
    )
}
