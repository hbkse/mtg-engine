use crate::ids::VICTIM_OF_NIGHT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Victim of Night: Destroy target non-Vampire, non-Werewolf, non-Zombie creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VICTIM_OF_NIGHT, "Victim of Night", "{B}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature()
                .not_subtype("Vampire")
                .not_subtype("Werewolf")
                .not_subtype("Zombie"),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
