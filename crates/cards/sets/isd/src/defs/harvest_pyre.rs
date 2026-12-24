use crate::ids::HARVEST_PYRE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Harvest Pyre: As an additional cost to cast this spell, exile X cards from your graveyard.
// Harvest Pyre deals X damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HARVEST_PYRE, "Harvest Pyre", "{1}{R}")
        .with_ability(Ability::AdditionalCost(Cost::ExileAnyNumber {
            filter: ObjectFilter::card_in_graveyard().you_control(),
            together: vec![],
        }))
        .spell(
            vec![TargetSpec::creature()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Aggregate {
                    over: Objects::ExiledForCost,
                    what: Aggregate::Count,
                },
            },
        )
}
