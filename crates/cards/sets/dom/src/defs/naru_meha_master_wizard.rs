use crate::helpers::*;
use crate::ids::NARU_MEHA_MASTER_WIZARD;
use mtg_engine_core::ability::{Ability, Keyword::Flash, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Naru Meha, Master Wizard: Flash
// When Naru Meha enters, copy target instant or sorcery spell you control. You may choose new targets for the copy.
// Other Wizards you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NARU_MEHA_MASTER_WIZARD,
        "Naru Meha, Master Wizard",
        "{2}{U}{U}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(instant_or_sorcery_spell().you_control())],
            Effect::copy_spell(0),
        )
        .with_text("When Naru Meha enters, copy target instant or sorcery spell you control. You may choose new targets for the copy."),
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent().subtype("Wizard").you_control().other(),
        1,
        1,
    ))
}
