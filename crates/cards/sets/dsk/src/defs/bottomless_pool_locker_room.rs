use crate::helpers::*;
use crate::ids::BOTTOMLESS_POOL_LOCKER_ROOM;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::TargetSpec;

// Bottomless Pool // Locker Room
// Bottomless Pool: When you unlock this door, return up to one target creature to its owner's hand.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
// Locker Room: Whenever one or more creatures you control deal combat damage to a player, draw a card.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
pub fn card() -> CardDefinition {
    let id = BOTTOMLESS_POOL_LOCKER_ROOM;
    CardDefinition::room(
        id.clone(),
        CardDefinition::enchantment(id.clone(), "Bottomless Pool", "{U}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::unlocks_this_door(),
                    vec![TargetSpec::creature().optional()],
                    Effect::ReturnToHand(Objects::Target(0)),
                )
                .with_text("When you unlock this door, return up to one target creature to its owner's hand."),
            ),
        CardDefinition::enchantment(id, "Locker Room", "{4}{U}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::OneOrMore(
                        EventFilter::player_dealt_damage(Who::Any, Some(true))
                            .source(creatures_you_control()),
                    ),
                    vec![],
                    Effect::draw(1),
                )
                .with_text("Whenever one or more creatures you control deal combat damage to a player, draw a card."),
            ),
    )
}
