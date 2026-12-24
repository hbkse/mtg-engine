use crate::helpers::*;
use crate::ids::CABAL_STRONGHOLD;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::{Black, Colorless};
use mtg_engine_core::target::ObjectFilter;

// Cabal Stronghold: {T}: Add {C}.
// {3}, {T}: Add {B} for each basic Swamp you control.
pub fn card() -> CardDefinition {
    CardDefinition::land(CABAL_STRONGHOLD, "Cabal Stronghold")
        .with_ability(tap_mana_ability(Effect::add_mana(Colorless)))
        .with_ability(mana_ability(
            vec![mana("{3}"), Cost::Tap],
            Effect::produce(ManaProduce::Per {
                mana: Black,
                filter: ObjectFilter::permanent()
                    .subtype("Swamp")
                    .supertype(Supertype::Basic)
                    .you_control(),
            }),
        ))
}
