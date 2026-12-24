use crate::ids::BALLISTA_CHARGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ballista Charger: Whenever this Vehicle attacks, it deals 1 damage to any target.
// Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BALLISTA_CHARGER, "Ballista Charger", "{5}")
        .with_subtypes(&["Vehicle"])
        .with_pt(6, 6)
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::any_target()],
                Effect::damage(1, 0),
            )
            .with_text("Whenever this Vehicle attacks, it deals 1 damage to any target."),
        )
        .with_ability(Ability::crew(3))
}
