use crate::helpers::*;
use crate::ids::BLOOD_ARTIST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blood Artist: Whenever this creature or another creature dies, target player loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLOOD_ARTIST, "Blood Artist", "{1}{B}", &["Vampire"], 0, 1).with_ability(
        Ability::triggered(
            Trigger::dies(this_or(ObjectFilter::creature())),
            vec![TargetSpec::player()],
            Effect::seq(vec![lose(1, PlayerRef::Target(0)), Effect::gain_life(1)]),
        )
        .with_text("Whenever this creature or another creature dies, target player loses 1 life and you gain 1 life."),
    )
}
