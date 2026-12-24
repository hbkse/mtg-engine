use crate::ids::FAILED_CONVERSION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Failed Conversion: Enchant creature
// Enchanted creature gets -4/-4.
// When enchanted creature dies, surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FAILED_CONVERSION,
        "Failed Conversion",
        "{4}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), -4, -4))
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            Effect::surveil(2),
        )
        .with_text("When enchanted creature dies, surveil 2."),
    )
}
