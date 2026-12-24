use crate::helpers::*;
use crate::ids::KEYS_TO_THE_HOUSE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Keys to the House: {1}, {T}, Sacrifice this artifact: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.
// {3}, {T}, Sacrifice this artifact: Lock or unlock a door of target Room you control. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(KEYS_TO_THE_HOUSE, "Keys to the House", "{1}")
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                search_basic_lands(1, CardDestination::Hand),
            )
            .with_text("{1}, {T}, Sacrifice this artifact: Search your library for a basic land card, reveal it, put it into your hand, then shuffle."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{3}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().subtype("Room").you_control(),
                )],
                // Rules 709.5f-g.
                Effect::lock_or_unlock_door(Objects::Target(0)),
            )
            .with_text("{3}, {T}, Sacrifice this artifact: Lock or unlock a door of target Room you control. Activate only as a sorcery."),
        )
}
