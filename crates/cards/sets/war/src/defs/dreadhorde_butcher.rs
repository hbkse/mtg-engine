use crate::helpers::*;
use crate::ids::DREADHORDE_BUTCHER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dreadhorde Butcher: Haste
// Whenever this creature deals combat damage to a player or planeswalker, put a +1/+1 counter on this creature.
// When this creature dies, it deals damage equal to its power to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREADHORDE_BUTCHER,
        "Dreadhorde Butcher",
        "{B}{R}",
        &["Zombie", "Warrior"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            combat_damage_to_player_or_planeswalker(ObjectFilter::attached_self()),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever this creature deals combat damage to a player or planeswalker, put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("When this creature dies, it deals damage equal to its power to any target."),
    )
}
