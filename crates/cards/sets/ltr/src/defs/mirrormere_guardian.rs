use crate::ids::MIRRORMERE_GUARDIAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mirrormere Guardian: When this creature dies, the Ring tempts you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIRRORMERE_GUARDIAN,
        "Mirrormere Guardian",
        "{2}{G}",
        &["Dwarf", "Soldier"],
        4,
        2,
    )
    .with_ability(
        Ability::triggered(Trigger::this_dies(), vec![], Effect::ring_tempts_you())
            .with_text("When this creature dies, the Ring tempts you."),
    )
}
