use crate::helpers::*;
use crate::ids::STONEWRIGHT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Stonewright: Soulbond (You may pair this creature with another unpaired creature when either enters. They remain paired for as long as you control both of them.)
// As long as Stonewright is paired with another creature, each of those creatures has "{R}: This creature gets +1/+0 until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STONEWRIGHT,
        "Stonewright",
        "{R}",
        &["Human", "Shaman"],
        1,
        1,
    )
    .soulbond()
    .with_ability(Ability::paired_creatures_have(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{R}: This creature gets +1/+0 until end of turn."),
    ))
}
