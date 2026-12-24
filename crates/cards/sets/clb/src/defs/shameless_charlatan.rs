use crate::helpers::*;
use crate::ids::SHAMELESS_CHARLATAN;
use mtg_engine_core::ability::{Ability, CopyExceptions};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Shameless Charlatan: Commander creatures you own have "{2}{U}: This creature becomes a copy of another target creature."
pub fn card() -> CardDefinition {
    background(SHAMELESS_CHARLATAN, "Shameless Charlatan", "{1}{U}").with_ability(
        commander_creatures_have(
            Ability::activated(
                vec![mana("{2}{U}")],
                vec![TargetSpec::creature().other()],
                // Rule 707.9: it has no exceptions and no duration.
                Effect::BecomeCopy {
                    what: Objects::This,
                    of: Objects::Target(0),
                    except: CopyExceptions::default(),
                    keep_this_ability: false,
                    until_end_of_turn: false,
                },
            )
            .with_text("{2}{U}: This creature becomes a copy of another target creature."),
        ),
    )
}
