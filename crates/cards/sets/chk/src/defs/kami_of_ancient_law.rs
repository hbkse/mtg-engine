use crate::ids::KAMI_OF_ANCIENT_LAW;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType::Enchantment;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Kami of Ancient Law: Sacrifice this creature: Destroy target enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAMI_OF_ANCIENT_LAW,
        "Kami of Ancient Law",
        "{1}{W}",
        &["Spirit"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("Sacrifice this creature: Destroy target enchantment."),
    )
}
