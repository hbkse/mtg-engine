use crate::helpers::*;
use crate::ids::SMOKY_LOUNGE_MISTY_SALON;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::{ManaRestriction, ManaType, SpecialActionKind};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Smoky Lounge // Misty Salon
// Smoky Lounge: At the beginning of your first main phase, add {R}{R}. Spend this mana only to cast Room spells and unlock doors.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
// Misty Salon: When you unlock this door, create an X/X blue Spirit creature token with flying, where X is the number of unlocked doors among Rooms you control.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
pub fn card() -> CardDefinition {
    let id = SMOKY_LOUNGE_MISTY_SALON;
    CardDefinition::room(
        id.clone(),
        CardDefinition::enchantment(id.clone(), "Smoky Lounge", "{2}{R}")
            .with_subtypes(&["Room"])
            .with_ability(
                // Rule 505.1a: the first main phase is the precombat one.
                Ability::triggered(
                    Trigger::step_begins(Step::PrecombatMain, Who::You),
                    vec![],
                    Effect::ProduceMana {
                        mana: ManaProduce::Fixed(vec![ManaType::Red, ManaType::Red]),
                        // Rules 106.6 / 116.2m: Room spells and unlock
                        // costs.
                        restriction: Some(ManaRestriction {
                            spells: Some(ObjectFilter::spell().subtype("Room")),
                            special_actions: vec![SpecialActionKind::UnlockDoor],
                            ..Default::default()
                        }),
                        rider: None,
                        persistent: false,
                    },
                )
                .with_text("At the beginning of your first main phase, add {R}{R}. Spend this mana only to cast Room spells and unlock doors."),
            ),
        CardDefinition::enchantment(id, "Misty Salon", "{3}{U}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::unlocks_this_door(),
                    vec![],
                    Effect::sized_tokens(
                        token("dsk", token_ids::SPIRIT_X_X_BLUE),
                        Amount::Fixed(1),
                        Amount::Aggregate {
                            over: Objects::Matching(
                                ObjectFilter::permanent().subtype("Room").you_control(),
                            ),
                            what: Aggregate::UnlockedDoors,
                        },
                    ),
                )
                .with_text("When you unlock this door, create an X/X blue Spirit creature token with flying, where X is the number of unlocked doors among Rooms you control."),
            ),
    )
}
