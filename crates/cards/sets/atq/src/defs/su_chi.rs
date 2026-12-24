use crate::ids::SU_CHI;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Su-Chi: When this creature dies, add {C}{C}{C}{C}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SU_CHI, "Su-Chi", "{4}", &["Construct"], 4, 4)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![],
                Effect::produce(ManaProduce::Fixed(vec![ManaType::Colorless; 4])),
            )
            .with_text("When this creature dies, add {C}{C}{C}{C}."),
        )
}
