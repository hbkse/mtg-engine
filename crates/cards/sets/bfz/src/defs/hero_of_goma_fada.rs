use crate::helpers::*;
use crate::ids::HERO_OF_GOMA_FADA;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Hero of Goma Fada: Rally — Whenever this creature or another Ally you control enters, creatures you control gain indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERO_OF_GOMA_FADA,
        "Hero of Goma Fada",
        "{4}{W}",
        &["Human", "Knight", "Ally"],
        4,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), another_ally_enters()]),
            vec![],
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control()),
                Keyword::Indestructible,
            ),
        )
        .with_text("Rally — Whenever this creature or another Ally you control enters, creatures you control gain indestructible until end of turn."),
    )
}
