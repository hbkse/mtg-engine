use crate::ids::MERFOLK_SKYSCOUT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Merfolk Skyscout: Flying
// Whenever this creature attacks or blocks, untap target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERFOLK_SKYSCOUT,
        "Merfolk Skyscout",
        "{2}{U}{U}",
        &["Merfolk", "Scout"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_attacks(),
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: None,
                },
            ]),
            vec![TargetSpec::permanent()],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("Whenever this creature attacks or blocks, untap target permanent."),
    )
}
