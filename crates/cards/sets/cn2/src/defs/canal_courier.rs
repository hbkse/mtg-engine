use crate::ids::CANAL_COURIER;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Canal Courier: When this creature enters, you become the monarch.
// Whenever this creature and another creature attack different players, this creature can't be blocked this combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CANAL_COURIER,
        "Canal Courier",
        "{5}{U}",
        &["Human", "Rogue"],
        3,
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::become_monarch(PlayerRef::Controller)).with_text("When this creature enters, you become the monarch."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::attacks(
                    ObjectFilter::attached_self().attacking_player(ControllerFilter::Any),
                )),
                condition: Condition::AmountAtLeast {
                    amount: Amount::opponents_attacked_this_combat(),
                    n: 2,
                },
            },
            vec![], // Rule 511.2.
            Effect::UntilEndOfCombat(Box::new(Effect::restrict(
                Objects::This,
                Restriction::CantBeBlocked,
            ))),
        )
        .with_text("Whenever this creature and another creature attack different players, this creature can't be blocked this combat."),
    )
}
