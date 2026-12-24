use crate::helpers::*;
use crate::ids::MISHRAS_HELIX;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mishra's Helix: {X}, {T}: Tap X target lands.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MISHRAS_HELIX, "Mishra's Helix", "{5}").with_ability(
        Ability::activated(
            vec![mana("{X}"), Cost::Tap],
            vec![
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land))
                    .exactly(Amount::X),
            ],
            Effect::Tap(Objects::EachTarget),
        )
        .with_text("{X}, {T}: Tap X target lands."),
    )
}
