use crate::helpers::ice_age::pitch;
use crate::ids::PYROKINESIS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Pyrokinesis: You may exile a red card from your hand rather than pay this spell's mana cost.
// Pyrokinesis deals 4 damage divided as you choose among any number of target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PYROKINESIS, "Pyrokinesis", "{4}{R}{R}")
        .with_ability(pitch(Color::Red, 0))
        .spell(
            vec![TargetSpec::creature().divided(4)],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Listings,
            },
        )
}
