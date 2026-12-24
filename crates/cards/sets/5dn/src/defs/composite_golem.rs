use crate::helpers::*;
use crate::ids::COMPOSITE_GOLEM;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::*;

// Composite Golem: Sacrifice this creature: Add {W}{U}{B}{R}{G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(COMPOSITE_GOLEM, "Composite Golem", "{6}", &["Golem"], 4, 4)
        .also_type(CardType::Artifact)
        .with_ability(mana_ability(
            vec![Cost::SacrificeThis],
            Effect::produce(ManaProduce::Fixed(vec![White, Blue, Black, Red, Green])),
        ))
}
