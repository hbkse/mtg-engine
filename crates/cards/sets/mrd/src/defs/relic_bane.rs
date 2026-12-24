use crate::helpers::*;
use crate::ids::RELIC_BANE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Relic Bane: Enchant artifact
// Enchanted artifact has "At the beginning of your upkeep, you lose 2 life."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        RELIC_BANE,
        "Relic Bane",
        "{1}{B}{B}",
        ObjectFilter::permanent().with_type(CardType::Artifact),
    )
    .with_ability(have(
        ObjectFilter::attached(),
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            lose(2, PlayerRef::Controller),
        )
        .with_text("At the beginning of your upkeep, you lose 2 life."),
    ))
}
