use crate::ids::LETHAL_THROWDOWN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lethal Throwdown: As an additional cost to cast this spell, sacrifice a creature or sacrifice a modified creature. (Equipment, Auras you control, and counters are modifications.)
// Destroy target creature or planeswalker. If the modified creature was sacrificed, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LETHAL_THROWDOWN, "Lethal Throwdown", "{B}")
        .with_ability(Ability::AdditionalCost(Cost::OneOf(vec![
            Cost::SacrificeMatching(ObjectFilter::creature()),
            Cost::SacrificeMatching(ObjectFilter::creature().modified(true)),
        ])))
        .spell(
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::when(Condition::CostOptionPaid(1), Effect::draw(1)),
            ]),
        )
}
