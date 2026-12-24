use crate::ids::INTREPID_PROVISIONER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Intrepid Provisioner: Trample
// When this creature enters, another target Human you control gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INTREPID_PROVISIONER,
        "Intrepid Provisioner",
        "{3}{G}",
        &["Human", "Scout"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Human").you_control().other(),
            )],
            Effect::pump(0, 2, 2),
        )
        .with_text("When this creature enters, another target Human you control gets +2/+2 until end of turn."),
    )
}
