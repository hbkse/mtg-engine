use crate::helpers::*;
use crate::ids::MERCADIAS_DOWNFALL;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Mercadia's Downfall: Each attacking creature gets +1/+0 until end of turn for each nonbasic land defending player controls.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MERCADIAS_DOWNFALL, "Mercadia's Downfall", "{2}{R}").spell(
        vec![],
        // Rules 608.2h / 611.2c: the attackers and the count are fixed as
        // it resolves.
        Effect::Pump {
            what: Objects::Matching(ObjectFilter::creature().attacking()),
            power: count(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .not_supertype(Supertype::Basic)
                    .controlled_by(ControllerFilter::DefendingPlayer),
            ),
            toughness: Amount::Fixed(0),
        },
    )
}
