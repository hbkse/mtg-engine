use crate::helpers::ice_age::snow_land;
use crate::ids::THERMOKARST;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thermokarst: Destroy target land. If that land was a snow land, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(THERMOKARST, "Thermokarst", "{1}{G}{G}").spell(
        // Rule 608.2h: the land as it last existed.
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: snow_land(),
                },
                Effect::gain_life(1),
            ),
        ]),
    )
}
