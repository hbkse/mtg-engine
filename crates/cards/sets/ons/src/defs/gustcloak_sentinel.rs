use crate::helpers::*;
use crate::ids::GUSTCLOAK_SENTINEL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gustcloak Sentinel: Whenever this creature becomes blocked, you may untap it and remove it from combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUSTCLOAK_SENTINEL,
        "Gustcloak Sentinel",
        "{2}{W}{W}",
        &["Human", "Soldier"],
        3,
        3,
    )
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
