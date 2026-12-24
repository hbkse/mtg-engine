use crate::helpers::*;
use crate::ids::EXPERIMENTAL_LAB_STAFF_ROOM;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Experimental Lab // Staff Room
// Experimental Lab: When you unlock this door, manifest dread, then put two +1/+1 counters and a trample counter on that creature.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
// Staff Room: Whenever a creature you control deals combat damage to a player, turn that creature face up or put a +1/+1 counter on it.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
pub fn card() -> CardDefinition {
    let id = EXPERIMENTAL_LAB_STAFF_ROOM;
    CardDefinition::room(
        id.clone(),
        CardDefinition::enchantment(id.clone(), "Experimental Lab", "{3}{G}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::unlocks_this_door(),
                    vec![],
                    Effect::seq(vec![
                        Effect::manifest_dread().named("manifested"),
                        plus_one(Objects::named("manifested"), 2),
                        put_counters(Objects::named("manifested"), named("trample"), 1),
                    ]),
                )
                .with_text("When you unlock this door, manifest dread, then put two +1/+1 counters and a trample counter on that creature."),
            ),
        CardDefinition::enchantment(id, "Staff Room", "{2}{G}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::deals_damage(
                        creatures_you_control(),
                        Some(true),
                        DamageRecipient::Player(Who::Any),
                    ),
                    vec![],
                    // Rule 608.2d: an impossible option can't be chosen, so
                    // a face-up creature gets the counter.
                    Effect::if_else(
                        one_exists(
                            ObjectFilter::permanent()
                                .face_down(true)
                                .with(Predicate::Is(Objects::Triggering)),
                        ),
                        Effect::ChoiceOf(vec![
                            Effect::TurnFaceUp(Objects::Triggering),
                            plus_one_counter(Objects::Triggering),
                        ]),
                        plus_one_counter(Objects::Triggering),
                    ),
                )
                .with_text("Whenever a creature you control deals combat damage to a player, turn that creature face up or put a +1/+1 counter on it."),
            ),
    )
}
