use crate::helpers::*;
use crate::ids::BEACON_BOLT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Beacon Bolt: Beacon Bolt deals damage to target creature equal to the total number of instant and sorcery cards you own in exile and in your graveyard.
// Jump-start (You may cast this card from your graveyard by discarding a card in addition to paying its other costs. Then exile this card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BEACON_BOLT, "Beacon Bolt", "{1}{U}{R}")
        .with_ability(Ability::jump_start())
        .spell(
            vec![TargetSpec::creature()],
            // The spell is still on the stack while it counts: it doesn't
            // count itself (ruling).
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: izzet_spell_cards_you_own(),
            },
        )
}
