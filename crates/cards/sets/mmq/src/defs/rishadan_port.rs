use crate::helpers::*;
use crate::ids::RISHADAN_PORT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rishadan Port: {T}: Add {C}.
// {1}, {T}: Tap target land.
pub fn card() -> CardDefinition {
    CardDefinition::land(RISHADAN_PORT, "Rishadan Port")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Land),
                )],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("{1}, {T}: Tap target land."),
        )
}
