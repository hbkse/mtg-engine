use crate::ids::KEENING_APPARITION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Keening Apparition: Sacrifice this creature: Destroy target enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEENING_APPARITION,
        "Keening Apparition",
        "{1}{W}",
        &["Spirit"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("Sacrifice this creature: Destroy target enchantment."),
    )
}
