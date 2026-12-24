use crate::ids::PEACE_STRIDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Peace Strider: When this creature enters, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PEACE_STRIDER, "Peace Strider", "{4}", &["Construct"], 3, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::when_enters(Effect::gain_life(3))
                .with_text("When this creature enters, you gain 3 life."),
        )
}
