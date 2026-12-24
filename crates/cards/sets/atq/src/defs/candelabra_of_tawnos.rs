use crate::helpers::*;
use crate::ids::CANDELABRA_OF_TAWNOS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Candelabra of Tawnos: {X}, {T}: Untap X target lands.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CANDELABRA_OF_TAWNOS, "Candelabra of Tawnos", "{1}").with_ability(
        Ability::activated(
            vec![mana("{X}"), Cost::Tap],
            vec![
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land))
                    .exactly(Amount::X),
            ],
            Effect::Untap(Objects::EachTarget),
        )
        .with_text("{X}, {T}: Untap X target lands."),
    )
}
