use crate::helpers::*;
use crate::ids::ROCKSTEADY_MUTANT_MARAUDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Rocksteady, Mutant Marauder: Partner with Bebop, Skull & Crossbones (When this creature enters, target player may put Bebop into their hand from their library, then shuffle.)
// Trample
// Whenever another nontoken creature you control enters, put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROCKSTEADY_MUTANT_MARAUDER,
        "Rocksteady, Mutant Marauder",
        "{2}{G}",
        &["Rhino", "Mutant"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .partner_with("Bebop, Skull & Crossbones")
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().token(false).other()),
            vec![TargetSpec::creature()],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("Whenever another nontoken creature you control enters, put a +1/+1 counter on target creature."),
    )
}
