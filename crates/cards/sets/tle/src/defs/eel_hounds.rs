use crate::helpers::*;
use crate::ids::EEL_HOUNDS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Eel-Hounds: Trample (This creature can deal excess combat damage to the player it's attacking.)
// Whenever this creature attacks, another target creature you control gets +2/+2 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EEL_HOUNDS, "Eel-Hounds", "{3}{G}", &["Fish", "Dog"], 4, 2)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(creatures_you_control().other())],
                pump_and_grant(0, 2, 2, Keyword::Trample),
            )
            .with_text("Whenever this creature attacks, another target creature you control gets +2/+2 and gains trample until end of turn."),
        )
}
