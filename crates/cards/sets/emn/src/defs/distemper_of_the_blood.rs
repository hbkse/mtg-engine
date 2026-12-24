use crate::helpers::*;
use crate::ids::DISTEMPER_OF_THE_BLOOD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Distemper of the Blood: Target creature gets +2/+2 and gains trample until end of turn.
// Madness {R} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DISTEMPER_OF_THE_BLOOD, "Distemper of the Blood", "{1}{R}")
        .with_ability(Ability::madness("{R}"))
        .spell(
            vec![TargetSpec::creature()],
            pump_and_grant(0, 2, 2, Keyword::Trample),
        )
}
