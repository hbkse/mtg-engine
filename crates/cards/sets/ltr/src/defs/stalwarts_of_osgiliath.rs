use crate::helpers::*;
use crate::ids::STALWARTS_OF_OSGILIATH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Stalwarts of Osgiliath: When this creature enters, the Ring tempts you.
// Whenever you draw your second card each turn, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STALWARTS_OF_OSGILIATH,
        "Stalwarts of Osgiliath",
        "{4}{W}",
        &["Human", "Soldier"],
        4,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::ring_tempts_you())
            .with_text("When this creature enters, the Ring tempts you."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text(
            "Whenever you draw your second card each turn, put a +1/+1 counter on this creature.",
        ),
    )
}
