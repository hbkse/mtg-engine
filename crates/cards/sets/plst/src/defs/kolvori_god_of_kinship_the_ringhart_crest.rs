use crate::helpers::*;
use crate::ids::KOLVORI_GOD_OF_KINSHIP_THE_RINGHART_CREST;
use mtg_engine_core::ability::{Ability, Cost, EnterChoiceKind, Keyword::*, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, ManaProduce, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Kolvori, God of Kinship: As long as you control three or more legendary creatures, Kolvori gets +4/+2 and has vigilance.
// {1}{G}, {T}: Look at the top six cards of your library. You may reveal a legendary creature card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
// // The Ringhart Crest: As The Ringhart Crest enters, choose a creature type.
// {T}: Add {G}. Spend this mana only to cast a creature spell of the chosen type or a legendary creature spell.
pub fn card() -> CardDefinition {
    let three_legends = || Condition::AmountAtLeast {
        amount: count(
            ObjectFilter::creature()
                .supertype(Supertype::Legendary)
                .you_control(),
        ),
        n: 3,
    };
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::creature(
        KOLVORI_GOD_OF_KINSHIP_THE_RINGHART_CREST,
        "Kolvori, God of Kinship",
        "{2}{G}{G}",
        &["God"],
        2,
        4,
    )
    .legendary()
    .with_ability(Ability::as_long_as(
        three_legends(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(4),
            toughness: Amount::Fixed(2),
        },
    ))
    .with_ability(Ability::as_long_as(
        three_legends(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Vigilance)),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}"), Cost::Tap],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(6),
                filter: ObjectFilter::card_in_library()
                    .with_type(CardType::Creature)
                    .supertype(Supertype::Legendary),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        )
        .with_text("{1}{G}, {T}: Look at the top six cards of your library. You may reveal a legendary creature card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
    )
    .with_modal_back_face(
        CardDefinition::artifact(
            KOLVORI_GOD_OF_KINSHIP_THE_RINGHART_CREST,
            "The Ringhart Crest",
            "{1}{G}",
        )
        .legendary()
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(Ability::mana_ability(
            vec![Cost::Tap],
            Effect::ProduceMana {
                mana: ManaProduce::Fixed(vec![ManaType::Green]),
                restriction: Some(ManaRestriction {
                    spells: Some(
                        any()
                            .with_type(CardType::Creature)
                            .any_of(vec![any().chosen_type(), any().supertype(Supertype::Legendary)]),
                    ),
                    ..Default::default()
                }),
                rider: None,
                persistent: false,
            },
        )),
    )
}
