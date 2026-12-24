use crate::ids::THERMAL_NAVIGATOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::card::CardType::Artifact;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Thermal Navigator: Sacrifice an artifact: This creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THERMAL_NAVIGATOR,
        "Thermal Navigator",
        "{3}",
        &["Construct"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().with_type(Artifact),
            )],
            vec![],
            Effect::gain_keyword(Objects::This, Flying),
        )
        .with_text("Sacrifice an artifact: This creature gains flying until end of turn."),
    )
}
