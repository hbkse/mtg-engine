use crate::helpers::*;
use crate::ids::BLOOD_HUSTLER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Blood Hustler: Whenever you commit a crime, put a +1/+1 counter on this creature. This ability triggers only once each turn. (Targeting opponents, anything they control, and/or cards in their graveyards is a crime.)
// {3}{B}: Target opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOOD_HUSTLER,
        "Blood Hustler",
        "{1}{B}",
        &["Vampire", "Rogue"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::commits_crime(Who::You),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("Whenever you commit a crime, put a +1/+1 counter on this creature. This ability triggers only once each turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{B}")],
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Fixed(1),
                },
                Effect::gain_life(1),
            ]),
        )
        .with_text("{3}{B}: Target opponent loses 1 life and you gain 1 life."),
    )
}
