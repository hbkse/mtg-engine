use crate::helpers::*;
use crate::ids::COILING_STALKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{Predicate, TargetSpec};

// Coiling Stalker: Ninjutsu {1}{G} ({1}{G}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
// Whenever this creature deals combat damage to a player, put a +1/+1 counter on target creature you control that doesn't have a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COILING_STALKER,
        "Coiling Stalker",
        "{1}{G}",
        &["Snake", "Ninja"],
        2,
        1,
    )
    .with_ability(Ability::ninjutsu("{1}{G}"))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(creatures_you_control().with(
                Predicate::Not(Box::new(Predicate::Counter(CounterKind::PlusOnePlusOne))),
            ))],
            plus_counter(0),
        )
        .with_text("Whenever this creature deals combat damage to a player, put a +1/+1 counter on target creature you control that doesn't have a +1/+1 counter on it."),
    )
}
