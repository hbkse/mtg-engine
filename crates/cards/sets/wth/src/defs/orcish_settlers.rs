use crate::helpers::*;
use crate::ids::ORCISH_SETTLERS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Orcish Settlers: {X}{X}{R}, {T}, Sacrifice this creature: Destroy X target lands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ORCISH_SETTLERS, "Orcish Settlers", "{1}{R}", &["Orc"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{X}{X}{R}"), Cost::Tap, Cost::SacrificeThis],
                vec![
                    TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land))
                        .exactly(Amount::X),
                ],
                Effect::Destroy(Objects::EachTarget),
            )
            .with_text("{X}{X}{R}, {T}, Sacrifice this creature: Destroy X target lands."),
        )
}
