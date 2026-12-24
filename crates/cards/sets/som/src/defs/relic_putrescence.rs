use crate::ids::RELIC_PUTRESCENCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Relic Putrescence: Enchant artifact
// Whenever enchanted artifact becomes tapped, its controller gets a poison counter.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        RELIC_PUTRESCENCE,
        "Relic Putrescence",
        "{2}{B}",
        ObjectFilter::permanent().with_type(CardType::Artifact),
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached()),
            vec![],
            Effect::poison_counters(PlayerRef::ControllerOf(That::Triggering), 1),
        )
        .with_text(
            "Whenever enchanted artifact becomes tapped, its controller gets a poison counter.",
        ),
    )
}
