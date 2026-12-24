use crate::ids::HAUNTING_MISERY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Haunting Misery: As an additional cost to cast this spell, exile X creature cards from your graveyard.
// Haunting Misery deals X damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HAUNTING_MISERY, "Haunting Misery", "{1}{B}{B}")
        .with_ability(Ability::AdditionalCost(Cost::ExileAnyNumber {
            filter: ObjectFilter::card_in_graveyard()
                .you_own()
                .with_type(CardType::Creature),
            together: vec![],
        }))
        .spell(
            vec![TargetSpec::player_or_planeswalker()],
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
