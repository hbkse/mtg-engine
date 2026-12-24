use crate::helpers::*;
use crate::ids::MASTER_THE_WAY;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Master the Way: Draw a card. Master the Way deals damage to any target equal to the number of cards in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MASTER_THE_WAY, "Master the Way", "{3}{U}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::draw(1),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(ObjectFilter::card_in_hand().you_own()),
            },
        ]),
    )
}
