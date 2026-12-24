use crate::helpers::*;
use crate::ids::PALLADIUM_MYR;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Colorless;

// Palladium Myr: {T}: Add {C}{C}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PALLADIUM_MYR, "Palladium Myr", "{3}", &["Myr"], 2, 2)
        .also_type(Artifact)
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Fixed(vec![Colorless, Colorless])),
        ))
}
