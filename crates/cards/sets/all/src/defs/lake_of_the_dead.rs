use crate::helpers::*;
use crate::ids::LAKE_OF_THE_DEAD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Lake of the Dead: If this land would enter, sacrifice a Swamp instead. If you do, put this land onto the battlefield. If you don't, put it into its owner's graveyard.
// {T}: Add {B}.
// {T}, Sacrifice a Swamp: Add {B}{B}{B}{B}.
pub fn card() -> CardDefinition {
    let swamp = || ObjectFilter::permanent().subtype("Swamp");
    CardDefinition::land(LAKE_OF_THE_DEAD, "Lake of the Dead")
        .with_ability(Ability::enters_only_if_you_sacrifice(swamp(), 1))
        .with_ability(Ability::tap_for_mana(ManaType::Black))
        .with_ability(mana_ability(
            vec![Cost::Tap, Cost::SacrificeMatching(swamp().you_control())],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Black; 4])),
        ))
}
