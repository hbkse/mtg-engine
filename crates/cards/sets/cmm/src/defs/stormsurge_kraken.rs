use crate::helpers::*;
use crate::ids::STORMSURGE_KRAKEN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Stormsurge Kraken: Hexproof
// Lieutenant — As long as you control your commander, this creature gets +2/+2 and has "Whenever this creature becomes blocked, you may draw two cards."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORMSURGE_KRAKEN,
        "Stormsurge Kraken",
        "{3}{U}{U}",
        &["Kraken"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Hexproof])
    .with_ability(lieutenant(Ability::anthem(
        ObjectFilter::attached_self(),
        2,
        2,
    )))
    .with_ability(lieutenant(have(
        ObjectFilter::attached_self(),
        Ability::triggered(
            // Rule 509.3d: once, however many creatures block it.
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(2)),
            },
        )
        .with_text("Whenever this creature becomes blocked, you may draw two cards."),
    )))
}
