use crate::helpers::*;
use crate::ids::MAZIREK_KRAUL_DEATH_PRIEST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Mazirek, Kraul Death Priest: Flying
// Whenever a player sacrifices another permanent, put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MAZIREK_KRAUL_DEATH_PRIEST, "Mazirek, Kraul Death Priest", "{3}{B}{G}", &["Insect", "Shaman"], 2, 2)
        .legendary()
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::sacrificed(ObjectFilter::permanent().other()),
                vec![],
                plus_one_counter_on(Objects::Matching(creatures_you_control())),
            )
            .with_text("Whenever a player sacrifices another permanent, put a +1/+1 counter on each creature you control."),
        )
}
