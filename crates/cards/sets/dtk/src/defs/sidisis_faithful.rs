use crate::ids::SIDISIS_FAITHFUL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sidisi's Faithful: Exploit (When this creature enters, you may sacrifice a creature.)
// When this creature exploits a creature, return target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIDISIS_FAITHFUL,
        "Sidisi's Faithful",
        "{U}",
        &["Snake", "Wizard"],
        0,
        4,
    )
    .with_ability(Ability::exploit())
    .with_ability(
        Ability::triggered(
            Trigger::exploits(ObjectFilter::creature()),
            vec![TargetSpec::creature()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text(
            "When this creature exploits a creature, return target creature to its owner's hand.",
        ),
    )
}
