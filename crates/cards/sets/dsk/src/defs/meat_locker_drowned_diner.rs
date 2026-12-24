use crate::helpers::*;
use crate::ids::MEAT_LOCKER_DROWNED_DINER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Meat Locker // Drowned Diner
// Meat Locker: When you unlock this door, tap up to one target creature and put two stun counters on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
// Drowned Diner: When you unlock this door, draw three cards, then discard a card.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
pub fn card() -> CardDefinition {
    let id = MEAT_LOCKER_DROWNED_DINER;
    CardDefinition::room(
        id.clone(),
        CardDefinition::enchantment(id.clone(), "Meat Locker", "{2}{U}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::unlocks_this_door(),
                    vec![TargetSpec::creature().optional()],
                    tap_and_stun_counters(Objects::Target(0), Amount::Fixed(2)),
                )
                .with_text("When you unlock this door, tap up to one target creature and put two stun counters on it."),
            ),
        CardDefinition::enchantment(id, "Drowned Diner", "{3}{U}{U}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::unlocks_this_door(),
                    vec![],
                    Effect::seq(vec![Effect::draw(3), discard(1)]),
                )
                .with_text("When you unlock this door, draw three cards, then discard a card."),
            ),
    )
}
