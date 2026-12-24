use crate::helpers::*;
use crate::ids::MOLTEN_RAIN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Molten Rain: Destroy target land. If that land was nonbasic, Molten Rain deals 2 damage to the land's controller.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MOLTEN_RAIN, "Molten Rain", "{1}{R}{R}").spell(
        vec![TargetSpec::object(land())],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            // Rule 608.2h: judged as the land last existed.
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::in_zone(FilterZone::Any).not_supertype(Supertype::Basic),
                },
                Effect::damage(2, DamageTo::Players(PlayerRef::ControllerOfTarget(0))),
            ),
        ]),
    )
}
