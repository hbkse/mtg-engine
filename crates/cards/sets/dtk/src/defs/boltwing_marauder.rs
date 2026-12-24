use crate::helpers::*;
use crate::ids::BOLTWING_MARAUDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Boltwing Marauder: Flying
// Whenever another creature you control enters, target creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BOLTWING_MARAUDER, "Boltwing Marauder", "{3}{B}{R}", &["Dragon"], 5, 4)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            another_creature_enters(),
            vec![TargetSpec::creature()],
            Effect::pump(0, 2, 0),
        )
        .with_text("Whenever another creature you control enters, target creature gets +2/+0 until end of turn."),
    )
}
