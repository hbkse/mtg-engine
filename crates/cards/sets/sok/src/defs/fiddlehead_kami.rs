use crate::helpers::*;
use crate::ids::FIDDLEHEAD_KAMI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Fiddlehead Kami: Whenever you cast a Spirit or Arcane spell, regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIDDLEHEAD_KAMI,
        "Fiddlehead Kami",
        "{4}{G}",
        &["Spirit"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            you_cast_spirit_or_arcane(),
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("Whenever you cast a Spirit or Arcane spell, regenerate this creature."),
    )
}
