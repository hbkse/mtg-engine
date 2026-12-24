use crate::helpers::control_at_least;
use crate::ids::BULL_RUSH_BRUISER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Bull-Rush Bruiser: Whenever this creature attacks, if your team controls another Warrior, this creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BULL_RUSH_BRUISER,
        "Bull-Rush Bruiser",
        "{3}{R}",
        &["Minotaur", "Warrior"],
        4,
        3,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            control_at_least(
                ObjectFilter::permanent()
                    .subtype("Warrior")
                    .you_control()
                    .other(),
                1,
            ),
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
        )
        .with_text("Whenever this creature attacks, if your team controls another Warrior, this creature gains first strike until end of turn."),
    )
}
