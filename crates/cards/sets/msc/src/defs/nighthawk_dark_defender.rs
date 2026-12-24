use crate::ids::NIGHTHAWK_DARK_DEFENDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nighthawk, Dark Defender: Flying
// Whenever Nighthawk or another Hero you control enters, target creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHTHAWK_DARK_DEFENDER,
        "Nighthawk, Dark Defender",
        "{1}{W}",
        &["Human", "Hero"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().you_control().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent().subtype("Hero"),
            ])),
            vec![TargetSpec::creature()],
            Effect::pump(0, 1, 1),
        )
        .with_text("Whenever Nighthawk or another Hero you control enters, target creature gets +1/+1 until end of turn."),
    )
}
