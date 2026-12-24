use crate::ids::CADUCEUS_STAFF_OF_HERMES;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Caduceus, Staff of Hermes: Equipped creature has lifelink.
// As long as you have 30 or more life, equipped creature gets +5/+5 and has indestructible and "Prevent all damage that would be dealt to this creature."
// Equip {W}{W}
pub fn card() -> CardDefinition {
    let while_thirty = |ability| {
        Ability::as_long_as(
            Condition::AmountAtLeast {
                amount: Amount::LifeOf(PlayerRef::Controller),
                n: 30,
            },
            ability,
        )
    };
    let equipped_has = |ability| StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(ability),
    };
    CardDefinition::equipment(
        CADUCEUS_STAFF_OF_HERMES,
        "Caduceus, Staff of Hermes",
        "{2}{W}",
        "{W}{W}",
    )
    .legendary()
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Lifelink))
    .with_ability(while_thirty(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Fixed(5),
        toughness: Amount::Fixed(5),
    }))
    .with_ability(while_thirty(equipped_has(Ability::Keyword(
        Keyword::Indestructible,
    ))))
    .with_ability(while_thirty(equipped_has(Ability::Static(
        StaticAbility::Prevent {
            combat: None,
            to: Some(ObjectFilter::attached_self()),
            to_player: None,
            from: None,
            amount: Default::default(),
            then: None,
        },
    ))))
}
