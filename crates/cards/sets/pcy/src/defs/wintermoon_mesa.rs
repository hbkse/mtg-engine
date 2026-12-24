use crate::helpers::*;
use crate::ids::WINTERMOON_MESA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wintermoon Mesa: This land enters tapped.
// {T}: Add {C}.
// {2}, {T}, Sacrifice this land: Tap two target lands.
pub fn card() -> CardDefinition {
    CardDefinition::land(WINTERMOON_MESA, "Wintermoon Mesa")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![
                    TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land))
                        .exactly(Amount::Fixed(2)),
                ],
                Effect::Tap(Objects::EachTarget),
            )
            .with_text("{2}, {T}, Sacrifice this land: Tap two target lands."),
        )
}
