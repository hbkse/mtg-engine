use crate::helpers::*;
use crate::ids::SPIRALING_EMBERS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Spiraling Embers: Spiraling Embers deals damage to any target equal to the number of cards in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPIRALING_EMBERS, "Spiraling Embers", "{3}{R}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: cards_in_your_hand(),
            },
        )
}
