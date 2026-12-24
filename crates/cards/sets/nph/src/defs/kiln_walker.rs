use crate::ids::KILN_WALKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Kiln Walker: Whenever this creature attacks, it gets +3/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KILN_WALKER,
        "Kiln Walker",
        "{3}",
        &["Phyrexian", "Construct"],
        0,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self()),
            vec![],
            Effect::pump_self(3, 0),
        )
        .with_text("Whenever this creature attacks, it gets +3/+0 until end of turn."),
    )
}
