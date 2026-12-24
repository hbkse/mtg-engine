use crate::ids::UNDERWATER_TUNNEL_SLIMY_AQUARIUM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Underwater Tunnel // Slimy Aquarium
// Underwater Tunnel: When you unlock this door, surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
// Slimy Aquarium: When you unlock this door, manifest dread, then put a +1/+1 counter on that creature.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
pub fn card() -> CardDefinition {
    let id = UNDERWATER_TUNNEL_SLIMY_AQUARIUM;
    CardDefinition::room(
        id.clone(),
        CardDefinition::enchantment(id.clone(), "Underwater Tunnel", "{U}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(Trigger::unlocks_this_door(), vec![], Effect::surveil(2))
                    .with_text("When you unlock this door, surveil 2."),
            ),
        CardDefinition::enchantment(id, "Slimy Aquarium", "{3}{U}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::unlocks_this_door(),
                    vec![],
                    Effect::seq(vec![
                        Effect::manifest_dread().named("manifested"),
                        Effect::PutCounters {
                            on: Objects::named("manifested"),
                            counter: CounterKind::PlusOnePlusOne,
                            count: Amount::Fixed(1),
                        },
                    ]),
                )
                .with_text("When you unlock this door, manifest dread, then put a +1/+1 counter on that creature."),
            ),
    )
}
