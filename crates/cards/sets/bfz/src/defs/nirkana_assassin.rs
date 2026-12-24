use crate::ids::NIRKANA_ASSASSIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Nirkana Assassin: Whenever you gain life, this creature gains deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIRKANA_ASSASSIN,
        "Nirkana Assassin",
        "{2}{B}",
        &["Vampire", "Assassin", "Ally"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Deathtouch),
        )
        .with_text("Whenever you gain life, this creature gains deathtouch until end of turn."),
    )
}
