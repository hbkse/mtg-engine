use crate::ids::HEXMARK_DESTROYER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Hexmark Destroyer: Multi-threat Eliminator — This creature can't be blocked except by six or more creatures.
// Unearth {4}{B}{B} ({4}{B}{B}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEXMARK_DESTROYER,
        "Hexmark Destroyer",
        "{4}{B}{B}",
        &["Necron"],
        6,
        6,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::MinBlockers(6),
    }))
    .with_ability(Ability::unearth("{4}{B}{B}"))
}
