use crate::helpers::*;
use crate::ids::MULTANI_YAVIMAYAS_AVATAR;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Multani, Yavimaya's Avatar: Reach, trample
// Multani gets +1/+1 for each land you control and each land card in your graveyard.
// {1}{G}, Return two lands you control to their owner's hand: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    // Lands you control on the battlefield plus land cards in your graveyard.
    let lands = || Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
            ObjectFilter::permanent().with_type(CardType::Land).you_control(),
            ObjectFilter::card_in_graveyard().with_type(CardType::Land).you_own(),
        ])),
        what: Aggregate::Count,
    };
    CardDefinition::creature(
        MULTANI_YAVIMAYAS_AVATAR,
        "Multani, Yavimaya's Avatar",
        "{4}{G}{G}",
        &["Elemental", "Avatar"],
        0,
        0,
    )
    .legendary()
    .with_keywords(&[Reach, Trample])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: lands(),
        toughness: lands(),
    }))
    .with_ability(graveyard_ability(
        vec![
            mana("{1}{G}"),
            Cost::ReturnMatching {
                filter: ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
                count: 2,
            },
        ],
        Effect::ReturnToHand(Objects::This),
        None,
        "{1}{G}, Return two lands you control to their owner's hand: Return this card from your graveyard to your hand.",
    ))
}
