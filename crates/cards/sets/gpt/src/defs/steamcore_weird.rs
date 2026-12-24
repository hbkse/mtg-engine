use crate::helpers::*;
use crate::ids::STEAMCORE_WEIRD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Steamcore Weird: When this creature enters, if {R} was spent to cast it, it deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STEAMCORE_WEIRD,
        "Steamcore Weird",
        "{3}{U}",
        &["Weird"],
        1,
        3,
    )
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::this_enters(),
            spent(ManaType::Red),
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(2),
            },
        )
        .with_text("When this creature enters, if {R} was spent to cast it, it deals 2 damage to any target."),
    )
}
