use crate::helpers::*;
use crate::ids::EYE_OF_DOOM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Eye of Doom: When this artifact enters, each player chooses a nonland permanent and puts a doom counter on it.
// {2}, {T}, Sacrifice this artifact: Destroy each permanent with a doom counter on it.
pub fn card() -> CardDefinition {
    let chooses = |player: PlayerRef, name: &'static str| {
        Effect::choose_objects(player, nonland_permanent(), 1).named(name)
    };
    let yours = || chooses(PlayerRef::Controller, "yours");
    let theirs = || chooses(PlayerRef::EachOpponent, "theirs");
    CardDefinition::artifact(EYE_OF_DOOM, "Eye of Doom", "{4}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                // Rules 608.2e, 101.4: the active player chooses first, each
                // knowing the choices before; then the counters are put. Each
                // player puts one on the permanent they chose, so one they
                // both chose gets two.
                Effect::if_else(
                    Condition::YourTurn,
                    Effect::seq(vec![yours(), theirs()]),
                    Effect::seq(vec![theirs(), yours()]),
                ),
                Effect::performed_by(
                    PlayerRef::Controller,
                    put_counters(Objects::named("yours"), named("doom"), 1),
                ),
                Effect::performed_by(
                    PlayerRef::EachOpponent,
                    put_counters(Objects::named("theirs"), named("doom"), 1),
                ),
            ]))
            .with_text("When this artifact enters, each player chooses a nonland permanent and puts a doom counter on it."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::Destroy(Objects::Matching(
                    ObjectFilter::permanent().with_counter(named("doom")),
                )),
            )
            .with_text("{2}, {T}, Sacrifice this artifact: Destroy each permanent with a doom counter on it."),
        )
}
