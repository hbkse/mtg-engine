use crate::helpers::*;
use crate::ids::OMINOUS_PARCEL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::TargetSpec;

// Ominous Parcel: {2}, {T}, Sacrifice this artifact: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.
// {5}, {T}, Sacrifice this artifact: It deals 4 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(OMINOUS_PARCEL, "Ominous Parcel", "{1}")
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                search_basic_lands(1, CardDestination::Hand),
            )
            .with_text("{2}, {T}, Sacrifice this artifact: Search your library for a basic land card, reveal it, put it into your hand, then shuffle."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{5}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::creature()],
                Effect::damage(4, 0),
            )
            .with_text("{5}, {T}, Sacrifice this artifact: It deals 4 damage to target creature."),
        )
}
