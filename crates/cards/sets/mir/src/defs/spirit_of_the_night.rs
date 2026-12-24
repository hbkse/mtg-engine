use crate::ids::SPIRIT_OF_THE_NIGHT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Spirit of the Night: Flying, trample, haste, protection from black
// Spirit of the Night has first strike as long as it's attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIRIT_OF_THE_NIGHT,
        "Spirit of the Night",
        "{6}{B}{B}{B}",
        &["Demon", "Spirit"],
        6,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Trample, Keyword::Haste])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
    ))
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::attached_self().attacking(),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
}
