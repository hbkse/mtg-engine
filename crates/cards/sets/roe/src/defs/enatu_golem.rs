use crate::ids::ENATU_GOLEM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Enatu Golem: When this creature dies, you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ENATU_GOLEM, "Enatu Golem", "{6}", &["Golem"], 3, 5)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(Trigger::this_dies(), vec![], Effect::gain_life(4))
                .with_text("When this creature dies, you gain 4 life."),
        )
}
