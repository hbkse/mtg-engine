use crate::ids::SWARMYARD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Swarmyard: {T}: Add {C}.
// {T}: Regenerate target Insect, Rat, Spider, or Squirrel. (The next time it would be destroyed this turn, instead tap it, remove it from combat, and heal all damage on it.)
pub fn card() -> CardDefinition {
    CardDefinition::land(SWARMYARD, "Swarmyard")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                // Rule 109.2: any permanent with one of those subtypes.
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .subtype("Insect")
                        .subtype("Rat")
                        .subtype("Spider")
                        .subtype("Squirrel"),
                )],
                Effect::regenerate(Objects::Target(0)),
            )
            .with_text("{T}: Regenerate target Insect, Rat, Spider, or Squirrel."),
        )
}
