use crate::ids::YUAN_SHAOS_INFANTRY;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Yuan Shao's Infantry: Whenever this creature attacks alone, this creature can't be blocked this combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YUAN_SHAOS_INFANTRY,
        "Yuan Shao's Infantry",
        "{3}{R}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks_alone(ObjectFilter::attached_self()),
            vec![],
            // Rule 511.2.
            Effect::UntilEndOfCombat(Box::new(Effect::restrict(
                Objects::This,
                Restriction::CantBeBlocked,
            ))),
        )
        .with_text(
            "Whenever this creature attacks alone, this creature can't be blocked this combat.",
        ),
    )
}
