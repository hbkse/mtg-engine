use crate::ids::KILO_APOGEE_MIND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kilo, Apogee Mind: Haste
// Whenever Kilo becomes tapped, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KILO_APOGEE_MIND,
        "Kilo, Apogee Mind",
        "{U}{R}{W}",
        &["Robot", "Artificer"],
        3,
        3,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            Effect::Proliferate,
        )
        .with_text("Whenever Kilo becomes tapped, proliferate."),
    )
}
