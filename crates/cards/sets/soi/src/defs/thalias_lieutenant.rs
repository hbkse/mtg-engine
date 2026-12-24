use crate::helpers::*;
use crate::ids::THALIAS_LIEUTENANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Thalia's Lieutenant: When this creature enters, put a +1/+1 counter on each other Human you control.
// Whenever another Human you control enters, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THALIAS_LIEUTENANT,
        "Thalia's Lieutenant",
        "{1}{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            plus_one(
                Objects::Matching(
                    ObjectFilter::permanent()
                        .subtype("Human")
                        .you_control()
                        .other(),
                ),
                1,
            ),
        )
        .with_text(
            "When this creature enters, put a +1/+1 counter on each other Human you control.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .subtype("Human")
                    .you_control()
                    .other(),
            ),
            vec![],
            plus_one(Objects::This, 1),
        )
        .with_text(
            "Whenever another Human you control enters, put a +1/+1 counter on this creature.",
        ),
    )
}
