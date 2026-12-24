use crate::ids::BARLS_CAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::TargetSpec;

// Barl's Cage: {3}: Target creature doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BARLS_CAGE, "Barl's Cage", "{4}").with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{3}").unwrap())],
            vec![TargetSpec::creature()],
            Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
        )
        .with_text("{3}: Target creature doesn't untap during its controller's next untap step."),
    )
}
