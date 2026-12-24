use crate::helpers::*;
use crate::ids::GUSTCLOAK_SKIRMISHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gustcloak Skirmisher: Flying
// Whenever this creature becomes blocked, you may untap it and remove it from combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUSTCLOAK_SKIRMISHER,
        "Gustcloak Skirmisher",
        "{3}{W}",
        &["Bird", "Soldier"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                by: None,
            },
            vec![],
            may_untap_and_leave_combat(Objects::This),
        )
        .with_text(
            "Whenever this creature becomes blocked, you may untap it and remove it from combat.",
        ),
    )
}
