use crate::helpers::*;
use crate::ids::KARDUR_DOOMSCOURGE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Kardur, Doomscourge: When Kardur enters, until your next turn, creatures your opponents control attack each combat if able and attack a player other than you if able.
// Whenever an attacking creature dies, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KARDUR_DOOMSCOURGE,
        "Kardur, Doomscourge",
        "{2}{B}{R}",
        &["Demon", "Berserker"],
        4,
        3,
    )
    .legendary()
    .with_ability(
        // "Attack a player other than you if able" can't be met in a
        // two-player game, so only the attack requirement is written.
        Ability::when_enters(// Rule 611.2c: a rule for the players' creatures, so it covers those
        // that enter later.
        Effect::UntilYourNextTurn(Box::new(Effect::grant_player_abilities(vec![
            Ability::Static(StaticAbility::Restriction {
                filter: opponents_creatures(),
                restriction: Restriction::AttacksEachCombatIfAble,
            }),
        ]))))
        .with_text("When Kardur enters, until your next turn, creatures your opponents control attack each combat if able and attack a player other than you if able."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().attacking()),
            vec![],
            drain(1),
        )
        .with_text("Whenever an attacking creature dies, each opponent loses 1 life and you gain 1 life."),
    )
}
