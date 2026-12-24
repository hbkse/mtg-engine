use crate::helpers::*;
use crate::ids::SPLASHY_SPELLCASTER;
use crate::token_ids::SORCERER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Splashy Spellcaster: Whenever you cast an instant or sorcery spell, create a Sorcerer Role token attached to up to one other target creature you control. (If you control another Role on it, put that one into the graveyard. Enchanted creature gets +1/+1 and has "Whenever this creature attacks, scry 1.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPLASHY_SPELLCASTER,
        "Splashy Spellcaster",
        "{3}{U}",
        &["Elemental", "Wizard"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(instant_or_sorcery_spell()),
            vec![TargetSpec::object(ObjectFilter::creature().you_control().other()).optional()],
            create_role(SORCERER, Objects::Target(0)),
        )
        .with_text("Whenever you cast an instant or sorcery spell, create a Sorcerer Role token attached to up to one other target creature you control."),
    )
}
