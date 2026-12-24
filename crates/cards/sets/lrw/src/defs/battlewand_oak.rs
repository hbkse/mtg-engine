use crate::ids::BATTLEWAND_OAK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Battlewand Oak: Whenever a Forest you control enters, this creature gets +2/+2 until end of turn.
// Whenever you cast a Treefolk spell, this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BATTLEWAND_OAK,
        "Battlewand Oak",
        "{2}{G}",
        &["Treefolk", "Warrior"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().subtype("Forest").you_control()),
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text(
            "Whenever a Forest you control enters, this creature gets +2/+2 until end of turn.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().subtype("Treefolk")),
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text(
            "Whenever you cast a Treefolk spell, this creature gets +2/+2 until end of turn.",
        ),
    )
}
