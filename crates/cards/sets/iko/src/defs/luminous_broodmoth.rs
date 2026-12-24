use crate::helpers::*;
use crate::ids::LUMINOUS_BROODMOTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Luminous Broodmoth: Flying
// Whenever a creature you control without flying dies, return it to the battlefield under its owner's control with a flying counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LUMINOUS_BROODMOTH, "Luminous Broodmoth", "{2}{W}{W}", &["Insect"], 3, 4)
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::triggered(
        Trigger::dies(creatures_you_control().without_keyword(Keyword::Flying)),
        vec![],
        Effect::PutOntoBattlefield {
            what: Objects::Triggering,
            owner_controls: true,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![(named("flying"), Amount::Fixed(1))],
        },
    )
    .with_text("Whenever a creature you control without flying dies, return it to the battlefield under its owner's control with a flying counter on it."))
}
