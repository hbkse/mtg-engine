use crate::helpers::*;
use crate::ids::FLAMING_FIST_OFFICER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Flaming Fist Officer: Whenever another creature you control leaves the battlefield, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLAMING_FIST_OFFICER,
        "Flaming Fist Officer",
        "{2}{W}",
        &["Gnome", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::leaves_battlefield(creatures_you_control().other()),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever another creature you control leaves the battlefield, put a +1/+1 counter on this creature."),
    )
}
