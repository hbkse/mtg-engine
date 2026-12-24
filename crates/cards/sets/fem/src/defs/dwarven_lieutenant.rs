use crate::helpers::*;
use crate::ids::DWARVEN_LIEUTENANT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dwarven Lieutenant: {1}{R}: Target Dwarf creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DWARVEN_LIEUTENANT,
        "Dwarven Lieutenant",
        "{R}{R}",
        &["Dwarf", "Soldier"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().subtype("Dwarf"),
            )],
            Effect::pump(0, 1, 0),
        )
        .with_text("{1}{R}: Target Dwarf creature gets +1/+0 until end of turn."),
    )
}
