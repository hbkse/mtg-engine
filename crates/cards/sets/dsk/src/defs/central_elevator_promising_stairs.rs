use crate::ids::CENTRAL_ELEVATOR_PROMISING_STAIRS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, CardDestination, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Central Elevator // Promising Stairs
// Central Elevator: When you unlock this door, search your library for a Room card that doesn't have the same name as a Room you control, reveal it, put it into your hand, then shuffle.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
// Promising Stairs: At the beginning of your upkeep, surveil 1. You win the game if there are eight or more different names among unlocked doors of Rooms you control.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
pub fn card() -> CardDefinition {
    let id = CENTRAL_ELEVATOR_PROMISING_STAIRS;
    let rooms_you_control = || ObjectFilter::permanent().subtype("Room").you_control();
    CardDefinition::room(
        id.clone(),
        CardDefinition::enchantment(id.clone(), "Central Elevator", "{3}{U}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::unlocks_this_door(),
                    vec![],
                    // Rules 201.2a / 709.4a: no name in common with any
                    // Room you control (a Room has its unlocked doors'
                    // names, 709.5).
                    Effect::Search {
                        shuffle: true,
                        filter: ObjectFilter::card_in_library()
                            .subtype("Room")
                            .different_name_from(rooms_you_control()),
                        max: Amount::Fixed(1),
                        together: vec![],
                        destination: CardDestination::Hand,
                    },
                )
                .with_text("When you unlock this door, search your library for a Room card that doesn't have the same name as a Room you control, reveal it, put it into your hand, then shuffle."),
            ),
        CardDefinition::enchantment(id, "Promising Stairs", "{2}{U}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::your_upkeep(),
                    vec![],
                    Effect::seq(vec![
                        Effect::surveil(1),
                        // Rule 104.2b: you win the game: each opponent
                        // loses it.
                        Effect::when(
                            Condition::AmountAtLeast {
                                amount: Amount::Aggregate {
                                    over: Objects::Matching(rooms_you_control()),
                                    what: Aggregate::DistinctNames,
                                },
                                n: 8,
                            },
                            Effect::win_the_game(),
                        ),
                    ]),
                )
                .with_text("At the beginning of your upkeep, surveil 1. You win the game if there are eight or more different names among unlocked doors of Rooms you control."),
            ),
    )
}
