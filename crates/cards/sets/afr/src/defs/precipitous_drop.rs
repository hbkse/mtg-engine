use crate::ids::PRECIPITOUS_DROP;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Precipitous Drop: Enchant creature
// When this Aura enters, venture into the dungeon. (Enter the first room or advance to the next room.)
// Enchanted creature gets -2/-2. It gets -5/-5 instead as long as you've completed a dungeon.
pub fn card() -> CardDefinition {
    let shrink = |n: i32| StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Fixed(-n),
        toughness: Amount::Fixed(-n),
    };
    CardDefinition::aura(
        PRECIPITOUS_DROP,
        "Precipitous Drop",
        "{2}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::venture())
            .with_text("When this Aura enters, venture into the dungeon."),
    )
    // Rule 309.7: the controller of the Aura is the one who completed it.
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(Condition::completed_dungeon(None))),
        shrink(2),
    ))
    .with_ability(Ability::as_long_as(
        Condition::completed_dungeon(None),
        shrink(5),
    ))
}
