use crate::helpers::*;
use crate::ids::KATILDA_DAWNHART_MARTYR_KATILDAS_RISING_DAWN;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Katilda, Dawnhart Martyr: Flying, lifelink, protection from Vampires
// Katilda's power and toughness are each equal to the number of permanents you control that are Spirits and/or enchantments.
// Disturb {3}{W}{W} (You may cast this card from your graveyard transformed for its disturb cost.)
// // Katilda's Rising Dawn: Enchant creature
// Enchanted creature has flying, lifelink, and protection from Vampires, and it gets +X/+X, where X is the number of permanents you control that are Spirits and/or enchantments.
// If Katilda's Rising Dawn would be put into a graveyard from anywhere, exile it instead.
pub fn card() -> CardDefinition {
    let spirits_and_enchantments = || {
        count(ObjectFilter::permanent().you_control().any_of(vec![
            ObjectFilter::permanent().subtype("Spirit"),
            ObjectFilter::permanent().with_type(CardType::Enchantment),
        ]))
    };
    let protection =
        || Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).subtype("Vampire"));
    CardDefinition::creature(
        KATILDA_DAWNHART_MARTYR_KATILDAS_RISING_DAWN,
        "Katilda, Dawnhart Martyr",
        "{1}{W}{W}",
        &["Spirit", "Warlock"],
        0,
        0,
    )
    .legendary()
    .star_pt(true, true)
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
    .with_ability(protection())
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: spirits_and_enchantments(),
            toughness: spirits_and_enchantments(),
        },
    ))
    .with_ability(Ability::disturb("{3}{W}{W}"))
    .with_back_face(
        CardDefinition::aura(
            KATILDA_DAWNHART_MARTYR_KATILDAS_RISING_DAWN,
            "Katilda's Rising Dawn",
            "",
            ObjectFilter::creature(),
        )
        .legendary()
        .with_color_indicator(&[Color::White])
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Lifelink))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(protection()),
        }))
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: spirits_and_enchantments(),
            toughness: spirits_and_enchantments(),
        }))
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::in_zone(FilterZone::Any).this(),
            },
            instead: Instead::Exile,
        })),
    )
}
