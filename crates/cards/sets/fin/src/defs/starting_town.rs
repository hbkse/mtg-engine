use crate::helpers::*;
use crate::ids::STARTING_TOWN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaProduce, PlayerRef};
use mtg_engine_core::mana::ManaType::Colorless;

// Starting Town: This land enters tapped unless it's your first, second, or third turn of the game.
// {T}: Add {C}.
// {T}, Pay 1 life: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::land(STARTING_TOWN, "Starting Town")
        .with_subtypes(&["Town"])
        .with_ability(enters_tapped_unless(Condition::All(vec![
            Condition::YourTurn,
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: Amount::TurnsTaken(PlayerRef::Controller),
                n: 4,
            })),
        ])))
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(mana_ability(
            vec![Cost::Tap, Cost::PayLife(1)],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
}
