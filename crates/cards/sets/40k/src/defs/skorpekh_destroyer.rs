use crate::ids::SKORPEKH_DESTROYER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Skorpekh Destroyer: Deathtouch
// Hyperphase Threshers — Whenever an artifact you control enters, this creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKORPEKH_DESTROYER,
        "Skorpekh Destroyer",
        "{2}{B}{B}",
        &["Necron"],
        4,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            ),
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
        )
        .with_text("Hyperphase Threshers — Whenever an artifact you control enters, this creature gains first strike until end of turn."),
    )
}
