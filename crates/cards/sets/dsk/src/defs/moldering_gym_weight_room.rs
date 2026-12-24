use crate::helpers::*;
use crate::ids::MOLDERING_GYM_WEIGHT_ROOM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Moldering Gym // Weight Room
// Moldering Gym: When you unlock this door, search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
// Weight Room: When you unlock this door, manifest dread, then put three +1/+1 counters on that creature.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
pub fn card() -> CardDefinition {
    let id = MOLDERING_GYM_WEIGHT_ROOM;
    CardDefinition::room(
        id.clone(),
        CardDefinition::enchantment(id.clone(), "Moldering Gym", "{2}{G}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::unlocks_this_door(),
                    vec![],
                    Effect::Search {
                        shuffle: true,
                        filter: ObjectFilter::basic_land_card_in_library(),
                        max: Amount::Fixed(1),
                        together: vec![],
                        destination: CardDestination::BattlefieldTapped,
                    },
                )
                .with_text("When you unlock this door, search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
            ),
        CardDefinition::enchantment(id, "Weight Room", "{5}{G}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::unlocks_this_door(),
                    vec![],
                    Effect::seq(vec![
                        Effect::manifest_dread().named("manifested"),
                        plus_one(Objects::named("manifested"), 3),
                    ]),
                )
                .with_text("When you unlock this door, manifest dread, then put three +1/+1 counters on that creature."),
            ),
    )
}
