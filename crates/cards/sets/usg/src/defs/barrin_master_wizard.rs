use crate::helpers::*;
use crate::ids::BARRIN_MASTER_WIZARD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Barrin, Master Wizard: {2}, Sacrifice a permanent: Return target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARRIN_MASTER_WIZARD,
        "Barrin, Master Wizard",
        "{1}{U}{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().you_control()),
            ],
            vec![TargetSpec::creature()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{2}, Sacrifice a permanent: Return target creature to its owner's hand."),
    )
}
