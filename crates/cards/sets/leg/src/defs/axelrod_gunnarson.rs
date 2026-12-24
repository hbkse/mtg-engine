use crate::ids::AXELROD_GUNNARSON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Axelrod Gunnarson: Trample
// Whenever a creature dealt damage by Axelrod Gunnarson this turn dies, you gain 1 life and Axelrod Gunnarson deals 1 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AXELROD_GUNNARSON,
        "Axelrod Gunnarson",
        "{4}{B}{B}{R}{R}",
        &["Giant"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().damaged_by_source()),
            vec![TargetSpec::player_or_planeswalker()],
            Effect::seq(vec![Effect::gain_life(1), Effect::damage(1, 0)]),
        )
        .with_text("Whenever a creature dealt damage by Axelrod Gunnarson this turn dies, you gain 1 life and Axelrod Gunnarson deals 1 damage to target player or planeswalker."),
    )
}
