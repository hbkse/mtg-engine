use crate::helpers::*;
use crate::ids::PARADISE_DRUID;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Paradise Druid: This creature has hexproof as long as it's untapped.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PARADISE_DRUID,
        "Paradise Druid",
        "{1}{G}",
        &["Elf", "Druid"],
        2,
        1,
    )
    .with_ability(self_static(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::attached_self().tapped(false),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
        },
    ))
    .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
}
