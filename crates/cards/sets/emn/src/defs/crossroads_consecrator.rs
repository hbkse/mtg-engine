use crate::helpers::*;
use crate::ids::CROSSROADS_CONSECRATOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Crossroads Consecrator: {G}, {T}: Target attacking Human gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CROSSROADS_CONSECRATOR,
        "Crossroads Consecrator",
        "{G}",
        &["Human", "Cleric"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().attacking().subtype("Human"),
            )],
            Effect::pump(0, 1, 1),
        )
        .with_text("{G}, {T}: Target attacking Human gets +1/+1 until end of turn."),
    )
}
