use crate::helpers::*;
use crate::ids::RATTLEBLAZE_SCARECROW;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Rattleblaze Scarecrow: This creature has persist as long as you control a black creature. (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
// This creature has haste as long as you control a red creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RATTLEBLAZE_SCARECROW,
        "Rattleblaze Scarecrow",
        "{6}",
        &["Scarecrow"],
        5,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(self_static(
        you_control_one(ObjectFilter::creature().color(Color::Black)),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::persist()),
        },
    ))
    .with_ability(self_static(
        you_control_one(ObjectFilter::creature().color(Color::Red)),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Haste)),
        },
    ))
}
