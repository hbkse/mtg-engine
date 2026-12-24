use crate::ids::ANODET_LURKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;

// Anodet Lurker: When this creature dies, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANODET_LURKER, "Anodet Lurker", "{5}", &["Construct"], 3, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::when_dies(Effect::gain_life(3))
                .with_text("When this creature dies, you gain 3 life."),
        )
}
