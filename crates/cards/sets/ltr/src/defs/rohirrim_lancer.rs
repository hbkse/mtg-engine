use crate::ids::ROHIRRIM_LANCER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Rohirrim Lancer: Menace (This creature can't be blocked except by two or more creatures.)
// When this creature dies, the Ring tempts you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROHIRRIM_LANCER,
        "Rohirrim Lancer",
        "{R}",
        &["Human", "Knight"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::when_dies(Effect::ring_tempts_you())
            .with_text("When this creature dies, the Ring tempts you."),
    )
}
