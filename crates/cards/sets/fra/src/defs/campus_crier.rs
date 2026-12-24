use crate::helpers::*;
use crate::ids::CAMPUS_CRIER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Campus Crier: {1}, Exile this card from your graveyard: Empower Jace 2. (...)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAMPUS_CRIER,
        "Campus Crier",
        "{1}{W}",
        &["Human", "Advisor"],
        3,
        1,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            from_graveyard: true,
            ..ActivatedAbility::new(
                vec![mana("{1}"), Cost::ExileThis],
                vec![],
                Effect::empower_jace(2),
            )
        })
        .with_text("{1}, Exile this card from your graveyard: Empower Jace 2."),
    )
}
