use crate::ids::LEY_DRUID;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ley Druid: {T}: Untap target land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LEY_DRUID, "Ley Druid", "{2}{G}", &["Human", "Druid"], 1, 1)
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
