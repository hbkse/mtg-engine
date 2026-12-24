use crate::ids::EXTRACT_A_CONFESSION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Extract a Confession: As an additional cost to cast this spell, you may collect evidence 6. (Exile cards with total mana value 6 or greater from your graveyard.)
// Each opponent sacrifices a creature of their choice. If evidence was collected, instead each opponent sacrifices a creature with the greatest power among creatures they control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXTRACT_A_CONFESSION, "Extract a Confession", "{1}{B}")
        .with_ability(Ability::OptionalAdditionalCost(Cost::collect_evidence(6)))
        .spell(
            vec![],
            Effect::if_else(
                Condition::AdditionalCostPaid,
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachOpponent,
                    filter: ObjectFilter::creature().greatest_power_among_its_controllers(),
                    count: Amount::Fixed(1),
                },
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachOpponent,
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
            ),
        )
}
