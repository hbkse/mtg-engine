use crate::ids::DWARVEN_BLOODBOILER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dwarven Bloodboiler: Tap an untapped Dwarf you control: Target creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DWARVEN_BLOODBOILER,
        "Dwarven Bloodboiler",
        "{R}{R}{R}",
        &["Dwarf"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(
                ObjectFilter::permanent().subtype("Dwarf").you_control(),
                1,
            )],
            vec![TargetSpec::creature()],
            Effect::pump(0, 2, 0),
        )
        .with_text(
            "Tap an untapped Dwarf you control: Target creature gets +2/+0 until end of turn.",
        ),
    )
}
