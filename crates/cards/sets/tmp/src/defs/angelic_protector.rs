use crate::ids::ANGELIC_PROTECTOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Angelic Protector: Flying
// Whenever this creature becomes the target of a spell or ability, this creature gets +0/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGELIC_PROTECTOR,
        "Angelic Protector",
        "{3}{W}",
        &["Angel"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::targeted(ObjectFilter::attached_self(), Who::Any),
            vec![],
            Effect::pump_self(0, 3),
        )
        .with_text("Whenever this creature becomes the target of a spell or ability, this creature gets +0/+3 until end of turn."),
    )
}
