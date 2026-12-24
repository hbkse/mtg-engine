use crate::helpers::mana;
use crate::ids::INCENDIARY_ORACLE;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Incendiary Oracle: {1}{R}: This creature gets +1/+0 until end of turn.
// If a creature dealt damage by this creature this turn would die, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INCENDIARY_ORACLE,
        "Incendiary Oracle",
        "{1}{R}",
        &["Human", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{1}{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{1}{R}: This creature gets +1/+0 until end of turn."),
    )
    // Rule 614.1a.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::creature().damaged_by_source(),
        },
        instead: Instead::Exile,
    }))
}
