use crate::helpers::*;
use crate::ids::TRAVEL_PREPARATIONS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Travel Preparations: Put a +1/+1 counter on each of up to two target creatures.
// Flashback {1}{W} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TRAVEL_PREPARATIONS, "Travel Preparations", "{1}{G}")
        .with_ability(Ability::flashback("{1}{W}"))
        .spell(
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            plus_one(Objects::EachTarget, 1),
        )
}
