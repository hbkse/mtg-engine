use crate::ids::ELECTROLYZE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Electrolyze: Electrolyze deals 2 damage divided as you choose among one or two targets.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ELECTROLYZE, "Electrolyze", "{1}{U}{R}").spell(
        // Rule 601.2d: the division is announced with the targets.
        vec![TargetSpec::any_target().divided_among_at_most(2, 2)],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Listings,
            },
            Effect::draw(1),
        ]),
    )
}
