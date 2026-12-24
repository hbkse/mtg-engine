use crate::ids::TREESHAKER_CHIMERA;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Treeshaker Chimera: All creatures able to block this creature do so.
// When this creature dies, draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TREESHAKER_CHIMERA,
        "Treeshaker Chimera",
        "{5}{G}{G}",
        &["Chimera"],
        8,
        5,
    )
    // Rule 509.1c: a requirement for every creature able to block it.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AllAbleToBlockDoSo,
    }))
    .with_ability(
        Ability::when_dies(Effect::draw(3)).with_text("When this creature dies, draw three cards."),
    )
}
