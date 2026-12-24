use crate::helpers::*;
use crate::ids::PIT_TRAP;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pit Trap: {2}, {T}, Sacrifice this artifact: Destroy target attacking creature without flying. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PIT_TRAP, "Pit Trap", "{2}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::creature().attacking().without_keyword(Flying),
            )],
            Effect::destroy_no_regeneration(Objects::Target(0)),
        )
        .with_text("{2}, {T}, Sacrifice this artifact: Destroy target attacking creature without flying. It can't be regenerated."),
    )
}
