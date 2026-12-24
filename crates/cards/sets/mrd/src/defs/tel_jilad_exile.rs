use crate::helpers::*;
use crate::ids::TEL_JILAD_EXILE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Tel-Jilad Exile: {1}{G}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEL_JILAD_EXILE,
        "Tel-Jilad Exile",
        "{3}{G}",
        &["Troll", "Warrior"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{1}{G}: Regenerate this creature."),
    )
}
