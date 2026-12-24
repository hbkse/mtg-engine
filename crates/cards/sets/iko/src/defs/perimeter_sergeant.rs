use crate::ids::PERIMETER_SERGEANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::ObjectFilter;

// Perimeter Sergeant: Whenever this creature attacks, other Humans you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PERIMETER_SERGEANT,
        "Perimeter Sergeant",
        "{2}{W}",
        &["Human", "Soldier"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::Pump {
                what: Objects::Matching(
                    ObjectFilter::permanent()
                        .you_control()
                        .subtype("Human")
                        .other(),
                ),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text(
            "Whenever this creature attacks, other Humans you control get +1/+0 until end of turn.",
        ),
    )
}
