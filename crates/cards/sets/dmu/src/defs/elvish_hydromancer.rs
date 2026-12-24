use crate::helpers::*;
use crate::ids::ELVISH_HYDROMANCER;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::TargetSpec;

// Elvish Hydromancer: Kicker {3}{U} (You may pay an additional {3}{U} as you cast this spell.)
// When this creature enters, if it was kicked, create a token that's a copy of target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVISH_HYDROMANCER,
        "Elvish Hydromancer",
        "{2}{G}",
        &["Elf", "Wizard"],
        3,
        2,
    )
    .with_ability(Ability::kicker("{3}{U}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![TargetSpec::creature().you_control()],
            token_copy(Objects::Target(0), CopyExceptions::default()),
        )
        .with_text("When this creature enters, if it was kicked, create a token that's a copy of target creature you control."),
    )
}
