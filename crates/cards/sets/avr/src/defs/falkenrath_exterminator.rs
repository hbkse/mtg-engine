use crate::helpers::*;
use crate::ids::FALKENRATH_EXTERMINATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Falkenrath Exterminator: Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.
// {2}{R}: This creature deals damage to target creature equal to the number of +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FALKENRATH_EXTERMINATOR, "Falkenrath Exterminator", "{1}{R}", &["Vampire", "Archer"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                plus_one(Objects::This, 1),
            )
            .with_text("Whenever this creature deals combat damage to a player, put a +1/+1 counter on it."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}{R}")],
                vec![TargetSpec::creature()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                    },
                },
            )
            .with_text("{2}{R}: This creature deals damage to target creature equal to the number of +1/+1 counters on this creature."),
        )
}
