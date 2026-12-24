use crate::helpers::*;
use crate::ids::BERSERK_MURLODONT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Berserk Murlodont: Whenever a Beast becomes blocked, it gets +1/+1 until end of turn for each creature blocking it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BERSERK_MURLODONT,
        "Berserk Murlodont",
        "{4}{G}",
        &["Beast"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: of_type("Beast"),
                each_creature: false,
                by: None,
            },
            vec![],
            pump_by(Objects::Triggering, blockers(), blockers()),
        )
        .with_text("Whenever a Beast becomes blocked, it gets +1/+1 until end of turn for each creature blocking it."),
    )
}

/// The creatures blocking the Beast that became blocked.
fn blockers() -> Amount {
    count(ObjectFilter::creature().blocking(ObjectFilter::creature().among(Objects::Triggering)))
}
