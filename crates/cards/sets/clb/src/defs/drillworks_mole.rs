use crate::helpers::*;
use crate::ids::DRILLWORKS_MOLE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Drillworks Mole: {2}, {T}: Put a +1/+1 counter on this creature and a +1/+1 counter on up to one target commander creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DRILLWORKS_MOLE, "Drillworks Mole", "{1}", &["Mole"], 1, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![TargetSpec::object(creatures_you_control().commander()).optional()],
                Effect::seq(vec![
                    plus_one_counter(Objects::This),
                    plus_one_counter(Objects::Target(0)),
                ]),
            )
            .with_text("{2}, {T}: Put a +1/+1 counter on this creature and a +1/+1 counter on up to one target commander creature you control."),
        )
}
