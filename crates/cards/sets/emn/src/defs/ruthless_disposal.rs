use crate::ids::RUTHLESS_DISPOSAL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ruthless Disposal: As an additional cost to cast this spell, discard a card and sacrifice a creature.
// Two target creatures each get -13/-13 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RUTHLESS_DISPOSAL, "Ruthless Disposal", "{4}{B}")
        .with_ability(Ability::AdditionalCost(Cost::DiscardCard))
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::creature(),
        )))
        .spell(
            vec![TargetSpec::creature().exactly(Amount::Fixed(2))],
            Effect::Pump {
                what: Objects::EachTarget,
                power: Amount::Fixed(-13),
                toughness: Amount::Fixed(-13),
            },
        )
}
