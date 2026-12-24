use crate::helpers::*;
use crate::ids::IRON_BULLY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Iron Bully: Menace
// When this creature enters, put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(IRON_BULLY, "Iron Bully", "{3}", &["Golem"], 1, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature()],
                plus_one_counter(Objects::Target(0)),
            )
            .with_text("When this creature enters, put a +1/+1 counter on target creature."),
        )
}
