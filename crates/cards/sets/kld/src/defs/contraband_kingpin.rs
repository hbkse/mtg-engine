use crate::ids::CONTRABAND_KINGPIN;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Contraband Kingpin: Lifelink
// Whenever an artifact you control enters, scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CONTRABAND_KINGPIN,
        "Contraband Kingpin",
        "{U}{B}",
        &["Aetherborn", "Rogue"],
        1,
        4,
    )
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            ),
            vec![],
            Effect::scry(1),
        )
        .with_text("Whenever an artifact you control enters, scry 1."),
    )
}
