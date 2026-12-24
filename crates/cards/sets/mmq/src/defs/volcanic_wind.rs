use crate::helpers::*;
use crate::ids::VOLCANIC_WIND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Volcanic Wind: Volcanic Wind deals X damage divided as you choose among any number of target creatures, where X is the number of creatures on the battlefield as you cast this spell.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VOLCANIC_WIND, "Volcanic Wind", "{4}{R}{R}").spell(
        // Rules 601.2b / 601.2d: X is computed as the spell is cast.
        vec![TargetSpec::creature().divided_amount(count(ObjectFilter::creature()))],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Listings,
        },
    )
}
