use crate::helpers::*;
use crate::ids::GUSTCLOAK_SAVIOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Gustcloak Savior: Flying
// Whenever a creature you control becomes blocked, you may untap that creature and remove it from combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUSTCLOAK_SAVIOR,
        "Gustcloak Savior",
        "{4}{W}",
        &["Bird", "Soldier"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: creatures_you_control(),
                each_creature: false,
                by: None,
            },
            vec![],
            may_untap_and_leave_combat(Objects::Triggering),
        )
        .with_text("Whenever a creature you control becomes blocked, you may untap that creature and remove it from combat."),
    )
}
