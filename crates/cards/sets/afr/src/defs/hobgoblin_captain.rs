use crate::ids::HOBGOBLIN_CAPTAIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};

// Hobgoblin Captain: Pack tactics — Whenever this creature attacks, if you attacked with creatures with total power 6 or greater this combat, this creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOBGOBLIN_CAPTAIN,
        "Hobgoblin Captain",
        "{1}{R}",
        &["Goblin", "Barbarian"],
        3,
        1,
    )
    // Rules 207.2c / 603.4.
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            Condition::attacked_with_total_power(6),
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
        )
        .with_text("Pack tactics — Whenever this creature attacks, if you attacked with creatures with total power 6 or greater this combat, this creature gains first strike until end of turn."),
    )
}
