use crate::helpers::*;
use crate::ids::JADE_GUARDIAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Jade Guardian: Hexproof (This creature can't be the target of spells or abilities your opponents control.)
// When this creature enters, put a +1/+1 counter on target Merfolk you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JADE_GUARDIAN,
        "Jade Guardian",
        "{3}{G}",
        &["Merfolk", "Shaman"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Hexproof])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Merfolk").you_control(),
            )],
            plus_counter(0),
        )
        .with_text("When this creature enters, put a +1/+1 counter on target Merfolk you control."),
    )
}
