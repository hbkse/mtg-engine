use crate::ids::SELECTIVE_SNARE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Selective Snare: Return X target creatures of the creature type of your choice to their owner's hands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SELECTIVE_SNARE, "Selective Snare", "{X}{U}")
        // Rules 601.2b-c: the type is chosen as the spell is cast, before
        // its targets.
        .with_ability(Ability::AdditionalCost(Cost::ChooseCreatureType))
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().chosen_type()).exactly(Amount::X)],
            Effect::ReturnToHand(Objects::EachTarget),
        )
}
