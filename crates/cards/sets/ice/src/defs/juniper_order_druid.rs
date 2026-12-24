use crate::ids::JUNIPER_ORDER_DRUID;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Juniper Order Druid: {T}: Untap target land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JUNIPER_ORDER_DRUID,
        "Juniper Order Druid",
        "{2}{G}",
        &["Human", "Cleric", "Druid"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("{T}: Untap target land."),
    )
}
