use crate::ids::CATHODION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Cathodion: When this creature dies, add {C}{C}{C}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CATHODION, "Cathodion", "{3}", &["Construct"], 3, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![],
                Effect::produce(ManaProduce::Fixed(vec![ManaType::Colorless; 3])),
            )
            .with_text("When this creature dies, add {C}{C}{C}."),
        )
}
