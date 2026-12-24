use crate::ids::HEXBANE_TORTOISE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Hexbane Tortoise: Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// Enlist (As this creature attacks, you may tap a nonattacking creature you control without summoning sickness. When you do, add its power to this creature's until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEXBANE_TORTOISE,
        "Hexbane Tortoise",
        "{2}{G}",
        &["Turtle"],
        3,
        2,
    )
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(Ability::enlist())
}
