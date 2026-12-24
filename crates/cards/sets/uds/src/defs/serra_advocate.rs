use crate::ids::SERRA_ADVOCATE;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Serra Advocate: Flying
// {T}: Target attacking or blocking creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SERRA_ADVOCATE, "Serra Advocate", "{3}{W}", &["Angel"], 2, 2)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
                Effect::pump(0, 2, 2),
            )
            .with_text("{T}: Target attacking or blocking creature gets +2/+2 until end of turn."),
        )
}
