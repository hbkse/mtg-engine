use crate::helpers::*;
use crate::ids::DUNE_CHANTER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Reach, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Dune Chanter: Reach
// Lands you control and land cards you own that aren't on the battlefield are Deserts in addition to their other types.
// Lands you control have "{T}: Add one mana of any color."
// {T}: Mill two cards. You gain 1 life for each land card milled this way.
pub fn card() -> CardDefinition {
    let lands_you_control = || ObjectFilter::permanent().with_type(Land).you_control();
    // Rule 613.1d: one static per place the lands can be (a land card is
    // never on the stack, 305.1).
    let are_deserts = |filter: ObjectFilter| {
        Ability::Static(StaticAbility::SetCharacteristics {
            filter,
            changes: CharacteristicChanges {
                add_subtypes: vec!["Desert".into()],
                ..Default::default()
            },
        })
    };
    CardDefinition::creature(
        DUNE_CHANTER,
        "Dune Chanter",
        "{2}{G}",
        &["Plant", "Druid"],
        2,
        3,
    )
    .with_keywords(&[Reach])
    .with_ability(are_deserts(lands_you_control()))
    .with_ability(are_deserts(
        ObjectFilter::card_in_hand().with_type(Land).you_own(),
    ))
    .with_ability(are_deserts(
        ObjectFilter::card_in_library().with_type(Land).you_own(),
    ))
    .with_ability(are_deserts(
        ObjectFilter::card_in_graveyard().with_type(Land).you_own(),
    ))
    .with_ability(are_deserts(
        ObjectFilter::card_in_exile().with_type(Land).you_own(),
    ))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: lands_you_control(),
        ability: Box::new(Ability::tap_for_mana_of_choice(&all_colors())),
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(2),
                }
                .named("milled"),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: count(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .with_type(Land)
                            .among(Objects::named("milled")),
                    ),
                },
            ]),
        )
        .with_text("{T}: Mill two cards. You gain 1 life for each land card milled this way."),
    )
}
