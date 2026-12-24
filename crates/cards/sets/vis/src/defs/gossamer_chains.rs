use crate::ids::GOSSAMER_CHAINS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gossamer Chains: Return this enchantment to its owner's hand: Prevent all combat damage that would be dealt by target unblocked creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GOSSAMER_CHAINS, "Gossamer Chains", "{W}{W}").with_ability(
        Ability::activated(
            vec![Cost::ReturnThisToHand],
            vec![TargetSpec::object(ObjectFilter::creature().unblocked())],
            DamageShield::dealt_by(Objects::Target(0)).combat().effect(),
        )
        .with_text("Return this enchantment to its owner's hand: Prevent all combat damage that would be dealt by target unblocked creature this turn."),
    )
}
