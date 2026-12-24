use crate::ids::FLESH_EATER_IMP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Flesh-Eater Imp: Flying
// Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
// Sacrifice a creature: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLESH_EATER_IMP,
        "Flesh-Eater Imp",
        "{3}{B}",
        &["Phyrexian", "Imp"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Infect])
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(ObjectFilter::creature())],
            vec![],
            mtg_engine_core::effect::Effect::pump_self(1, 1),
        )
        .with_text("Sacrifice a creature: This creature gets +1/+1 until end of turn."),
    )
}
