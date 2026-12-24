use crate::ids::VENGEFUL_DREAMS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vengeful Dreams: As an additional cost to cast this spell, discard X cards.
// Exile X target attacking creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VENGEFUL_DREAMS, "Vengeful Dreams", "{W}{W}")
        // Rules 107.3a / 601.2b: X announced as it's cast.
        .with_ability(Ability::AdditionalCost(Cost::DiscardX))
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().attacking()).exactly(Amount::X)],
            Effect::exile(Objects::EachTarget),
        )
}
