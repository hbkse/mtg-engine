use crate::helpers::*;
use crate::ids::WINGRATTLE_SCARECROW;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Wingrattle Scarecrow: This creature has flying as long as you control a blue creature.
// This creature has persist as long as you control a black creature. (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WINGRATTLE_SCARECROW,
        "Wingrattle Scarecrow",
        "{3}",
        &["Scarecrow"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(self_static(
        you_control_one(ObjectFilter::creature().color(Color::Blue)),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
    .with_ability(self_static(
        you_control_one(ObjectFilter::creature().color(Color::Black)),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::persist()),
        },
    ))
}
