use crate::helpers::*;
use crate::ids::MORGUE_BURST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Morgue Burst: Return target creature card from your graveyard to your hand. Morgue Burst deals damage to any target equal to the power of the card returned this way.
pub fn card() -> CardDefinition {
    // Rule 608.2h: the power of the card as it last existed in the
    // graveyard; with the creature target gone nothing is returned and no
    // damage is dealt.
    CardDefinition::sorcery(MORGUE_BURST, "Morgue Burst", "{4}{B}{R}").spell(
        vec![
            TargetSpec::object(creature_card_in_your_graveyard()),
            TargetSpec::any_target(),
        ],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)).named("returned"),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(1),
                amount: Amount::Quantity {
                    of: Objects::named("returned"),
                    what: Quantity::Power,
                },
            },
        ]),
    )
}
