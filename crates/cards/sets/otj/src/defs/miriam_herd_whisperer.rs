use crate::helpers::*;
use crate::ids::MIRIAM_HERD_WHISPERER;
use mtg_engine_core::ability::{Ability, Keyword::Hexproof, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};

// Miriam, Herd Whisperer: During your turn, Mounts and Vehicles you control have hexproof.
// Whenever a Mount or Vehicle you control attacks, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIRIAM_HERD_WHISPERER,
        "Miriam, Herd Whisperer",
        "{G}{W}",
        &["Human", "Druid"],
        3,
        2,
    )
    .legendary()
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: mount_or_vehicle().you_control(),
            ability: Box::new(Ability::Keyword(Hexproof)),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::attacks(mount_or_vehicle().you_control()),
            vec![],
            plus_counter(Objects::Triggering),
        )
        .with_text("Whenever a Mount or Vehicle you control attacks, put a +1/+1 counter on it."),
    )
}
