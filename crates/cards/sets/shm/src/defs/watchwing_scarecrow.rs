use crate::helpers::*;
use crate::ids::WATCHWING_SCARECROW;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Watchwing Scarecrow: This creature has vigilance as long as you control a white creature.
// This creature has flying as long as you control a blue creature.
pub fn card() -> CardDefinition {
    let grant = |k: Keyword| StaticAbility::GrantAbility {
        filter: ObjectFilter::attached_self(),
        ability: Box::new(Ability::Keyword(k)),
    };
    CardDefinition::creature(
        WATCHWING_SCARECROW,
        "Watchwing Scarecrow",
        "{4}",
        &["Scarecrow"],
        2,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(self_static(
        you_control_one(ObjectFilter::creature().color(Color::White)),
        grant(Keyword::Vigilance),
    ))
    .with_ability(self_static(
        you_control_one(ObjectFilter::creature().color(Color::Blue)),
        grant(Keyword::Flying),
    ))
}
