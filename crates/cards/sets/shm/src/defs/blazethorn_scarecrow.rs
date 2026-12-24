use crate::helpers::*;
use crate::ids::BLAZETHORN_SCARECROW;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Blazethorn Scarecrow: This creature has haste as long as you control a red creature.
// This creature has wither as long as you control a green creature. (It deals damage to creatures in the form of -1/-1 counters.)
pub fn card() -> CardDefinition {
    let grant = |k: Keyword| StaticAbility::GrantAbility {
        filter: ObjectFilter::attached_self(),
        ability: Box::new(Ability::Keyword(k)),
    };
    CardDefinition::creature(
        BLAZETHORN_SCARECROW,
        "Blazethorn Scarecrow",
        "{5}",
        &["Scarecrow"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(self_static(
        you_control_one(ObjectFilter::creature().color(Color::Red)),
        grant(Keyword::Haste),
    ))
    .with_ability(self_static(
        you_control_one(ObjectFilter::creature().color(Color::Green)),
        grant(Keyword::Wither),
    ))
}
