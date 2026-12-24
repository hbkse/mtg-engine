use crate::ids::ANGELHEART_PROTECTOR;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Angelheart Protector: When this creature enters, target creature you control gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGELHEART_PROTECTOR,
        "Angelheart Protector",
        "{2}{W}",
        &["Human", "Cleric"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().you_control()],
            Effect::gain_keyword(Objects::Target(0), Indestructible),
        )
        .with_text("When this creature enters, target creature you control gains indestructible until end of turn."),
    )
}
