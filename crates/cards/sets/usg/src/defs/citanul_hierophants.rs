use crate::helpers::*;
use crate::ids::CITANUL_HIEROPHANTS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// Citanul Hierophants: Creatures you control have "{T}: Add {G}."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CITANUL_HIEROPHANTS,
        "Citanul Hierophants",
        "{3}{G}",
        &["Human", "Druid"],
        3,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control(),
        ability: Box::new(
            tap_mana_ability(Effect::add_mana(ManaType::Green)).with_text("{T}: Add {G}."),
        ),
    }))
}
