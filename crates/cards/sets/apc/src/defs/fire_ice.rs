use crate::ids::FIRE_ICE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Fire // Ice
// Fire ({1}{R}, Instant): Fire deals 2 damage divided as you choose among one or two targets.
// Ice ({1}{U}, Instant): Tap target permanent.
// Draw a card.
pub fn card() -> CardDefinition {
    let id = FIRE_ICE;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Fire", "{1}{R}").spell(
            vec![TargetSpec::any_target().divided_among_at_most(2, 2)],
            // Rule 601.2d: each target's share is how many times it is listed.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Listings,
            },
        ),
        CardDefinition::instant(id, "Ice", "{1}{U}").spell(
            vec![TargetSpec::permanent()],
            Effect::seq(vec![Effect::Tap(Objects::Target(0)), Effect::draw(1)]),
        ),
    )
}
