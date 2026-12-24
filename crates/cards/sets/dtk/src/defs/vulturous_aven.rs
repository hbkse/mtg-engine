use crate::helpers::*;
use crate::ids::VULTUROUS_AVEN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vulturous Aven: Flying
// Exploit (When this creature enters, you may sacrifice a creature.)
// When this creature exploits a creature, you draw two cards and you lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VULTUROUS_AVEN,
        "Vulturous Aven",
        "{3}{B}",
        &["Bird", "Shaman"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::exploit())
    .with_ability(
        Ability::triggered(
            Trigger::exploits(ObjectFilter::creature()),
            vec![],
            Effect::seq(vec![Effect::draw(2), lose(2, PlayerRef::Controller)]),
        )
        .with_text(
            "When this creature exploits a creature, you draw two cards and you lose 2 life.",
        ),
    )
}
