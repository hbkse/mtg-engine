use crate::ids::EARTH_CULT_ELEMENTAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Earth-Cult Elemental: Siege Monster — When this creature enters, roll a d20.
// 1—9 | Each player sacrifices a permanent of their choice.
// 10—19 | Each opponent sacrifices a permanent of their choice.
// 20 | Each opponent sacrifices two permanents of their choice.
pub fn card() -> CardDefinition {
    let sacrifice = |player: PlayerRef, n: i32| Effect::PlayerSacrifices {
        player,
        filter: ObjectFilter::permanent(),
        count: Amount::Fixed(n),
    };
    CardDefinition::creature(
        EARTH_CULT_ELEMENTAL,
        "Earth-Cult Elemental",
        "{4}{R}{R}",
        &["Elemental"],
        6,
        6,
    )
    // Rules 706.3a / 701.21a.
    .with_ability(
        Ability::when_enters(Effect::roll_die(
            20,
            vec![
                (1, 9, sacrifice(PlayerRef::EachPlayer, 1)),
                (10, 19, sacrifice(PlayerRef::EachOpponent, 1)),
                (20, 20, sacrifice(PlayerRef::EachOpponent, 2)),
            ],
        ))
        .with_text("Siege Monster — When this creature enters, roll a d20."),
    )
}
