use crate::helpers::*;
use crate::ids::KONDAS_HATAMOTO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Konda's Hatamoto: Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
// As long as you control a legendary Samurai, this creature gets +1/+2 and has vigilance. (Attacking doesn't cause this creature to tap.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KONDAS_HATAMOTO,
        "Konda's Hatamoto",
        "{1}{W}",
        &["Human", "Samurai"],
        1,
        2,
    )
    .with_ability(Ability::bushido(1))
    .with_ability(Ability::as_long_as(
        control_at_least(
            ObjectFilter::permanent()
                .subtype("Samurai")
                .supertype(Supertype::Legendary)
                .you_control(),
            1,
        ),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(2),
        },
    ))
    .with_ability(Ability::as_long_as(
        control_at_least(
            ObjectFilter::permanent()
                .subtype("Samurai")
                .supertype(Supertype::Legendary)
                .you_control(),
            1,
        ),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Vigilance)),
        },
    ))
}
