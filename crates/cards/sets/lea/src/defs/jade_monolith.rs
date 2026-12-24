use crate::helpers::*;
use crate::ids::JADE_MONOLITH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jade Monolith: {1}: The next time a source of your choice would deal damage to target creature this turn, that source deals that damage to you instead.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(JADE_MONOLITH, "Jade Monolith", "{4}").with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![TargetSpec::creature()],
            DamageShield::to(DamageTo::Target(0))
                .next_time()
                .redirect_to(DamageTo::Players(PlayerRef::Controller))
                .from_chosen_source(ObjectFilter::permanent()),
        )
        .with_text("{1}: The next time a source of your choice would deal damage to target creature this turn, that source deals that damage to you instead."),
    )
}
