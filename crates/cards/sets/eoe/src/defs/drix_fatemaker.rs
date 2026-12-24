use crate::helpers::*;
use crate::ids::DRIX_FATEMAKER;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Drix Fatemaker: When this creature enters, put a +1/+1 counter on target creature.
// Each creature you control with a +1/+1 counter on it has trample.
// Warp {1}{G} (You may cast this card from your hand for its warp cost. Exile this creature at the beginning of the next end step, then you may cast it from exile on a later turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRIX_FATEMAKER,
        "Drix Fatemaker",
        "{3}{G}",
        &["Drix", "Wizard"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            plus_counter(0),
        )
        .with_text("When this creature enters, put a +1/+1 counter on target creature."),
    )
    .with_ability(Ability::grant(
        creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
        Trample,
    ))
    .with_ability(Ability::warp("{1}{G}"))
}
