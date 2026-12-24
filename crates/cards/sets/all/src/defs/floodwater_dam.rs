use crate::helpers::*;
use crate::ids::FLOODWATER_DAM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Floodwater Dam: {X}{X}{1}, {T}: Tap X target lands.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FLOODWATER_DAM, "Floodwater Dam", "{3}").with_ability(
        Ability::activated(
            vec![mana("{X}{X}{1}"), Cost::Tap],
            vec![
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land))
                    .exactly(Amount::X),
            ],
            Effect::Tap(Objects::EachTarget),
        )
        .with_text("{X}{X}{1}, {T}: Tap X target lands."),
    )
}
