use crate::ids::VENOMSAC_LAGAC;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Venomsac Lagac: Deathtouch
// Whenever this creature attacks while saddled, it gets +0/+3 until end of turn.
// Saddle 2 (Tap any number of other creatures you control with total power 2 or more: This Mount becomes saddled until end of turn. Saddle only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENOMSAC_LAGAC,
        "Venomsac Lagac",
        "{1}{G}",
        &["Lizard", "Mount"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self().saddled(true)),
            vec![],
            Effect::pump_self(0, 3),
        )
        .with_text(
            "Whenever this creature attacks while saddled, it gets +0/+3 until end of turn.",
        ),
    )
    .with_ability(Ability::saddle(2))
}
