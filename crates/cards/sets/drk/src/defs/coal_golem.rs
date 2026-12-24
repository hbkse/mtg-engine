use crate::helpers::*;
use crate::ids::COAL_GOLEM;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Coal Golem: {3}, Sacrifice this creature: Add {R}{R}{R}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(COAL_GOLEM, "Coal Golem", "{5}", &["Golem"], 3, 3)
        .also_type(CardType::Artifact)
        .with_ability(mana_ability(
            vec![mana("{3}"), Cost::SacrificeThis],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Red; 3])),
        ))
}
