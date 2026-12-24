use crate::helpers::*;
use crate::ids::FORGE_ARMOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Forge Armor: As an additional cost to cast this spell, sacrifice an artifact.
// Put X +1/+1 counters on target creature, where X is the sacrificed artifact's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FORGE_ARMOR, "Forge Armor", "{4}{R}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            artifact().you_control(),
        )))
        .spell(
            vec![TargetSpec::creature()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Quantity {
                    of: Objects::PermanentsPaidForCost,
                    what: Quantity::ManaValue,
                },
            },
        )
}
