use crate::ids::IMPACT_RESONANCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Impact Resonance: Impact Resonance deals X damage divided as you choose among any number of target creatures, where X is the greatest amount of damage dealt by a source to a permanent or player this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(IMPACT_RESONANCE, "Impact Resonance", "{1}{R}").spell(
        // Rule 601.2d: X is determined as the damage is divided.
        vec![
            TargetSpec::creature().divided_amount(Amount::GreatestDamageBySourceToRecipient {
                window: Window::ThisTurn,
            }),
        ],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Listings,
        },
    )
}
