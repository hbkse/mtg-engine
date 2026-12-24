use crate::helpers::*;
use crate::ids::THORNWATCH_SCARECROW;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Thornwatch Scarecrow: This creature has wither as long as you control a green creature. (It deals damage to creatures in the form of -1/-1 counters.)
// This creature has vigilance as long as you control a white creature.
pub fn card() -> CardDefinition {
    let grant = |k: Keyword| StaticAbility::GrantAbility {
        filter: ObjectFilter::attached_self(),
        ability: Box::new(Ability::Keyword(k)),
    };
    CardDefinition::creature(
        THORNWATCH_SCARECROW,
        "Thornwatch Scarecrow",
        "{6}",
        &["Scarecrow"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(self_static(
        you_control_one(ObjectFilter::creature().color(Color::Green)),
        grant(Keyword::Wither),
    ))
    .with_ability(self_static(
        you_control_one(ObjectFilter::creature().color(Color::White)),
        grant(Keyword::Vigilance),
    ))
}
