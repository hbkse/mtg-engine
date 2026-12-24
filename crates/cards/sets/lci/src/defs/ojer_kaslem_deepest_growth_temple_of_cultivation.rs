use crate::helpers::*;
use crate::ids::OJER_KASLEM_DEEPEST_GROWTH_TEMPLE_OF_CULTIVATION;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{FilterZone, ObjectFilter, Together};

// Ojer Kaslem, Deepest Growth: Trample
// Whenever Ojer Kaslem deals combat damage to a player, reveal that many cards from the top of your library. You may put a creature card and/or a land card from among them onto the battlefield. Put the rest on the bottom in a random order.
// When Ojer Kaslem dies, return it to the battlefield tapped and transformed under its owner's control.
// // Temple of Cultivation: (Transforms from Ojer Kaslem, Deepest Growth.)
// {T}: Add {G}.
// {2}{G}, {T}: Transform this land. Activate only if you control ten or more permanents and only as a sorcery.
pub fn card() -> CardDefinition {
    let card_of = |t: CardType| ObjectFilter::in_zone(FilterZone::Any).with_type(t);
    CardDefinition::creature(
        OJER_KASLEM_DEEPEST_GROWTH_TEMPLE_OF_CULTIVATION,
        "Ojer Kaslem, Deepest Growth",
        "{3}{G}{G}",
        &["God"],
        6,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                // Rule 701.20a: "that many": the damage dealt.
                Effect::Reveal(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::EventAmount),
                }),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryAmount(Amount::EventAmount),
                    filter: ObjectFilter::card_in_library()
                        .any_type(&[CardType::Creature, CardType::Land]),
                    min: 0,
                    max: 2,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    // "a creature card and/or a land card": at most one of each.
                    together: vec![Together::EachMatchesADifferent(vec![
                        card_of(CardType::Creature),
                        card_of(CardType::Land),
                    ])],
                },
            ]),
        )
        .with_text("Whenever Ojer Kaslem deals combat damage to a player, reveal that many cards from the top of your library. You may put a creature card and/or a land card from among them onto the battlefield. Put the rest on the bottom in a random order."),
    )
    .with_ability(
        Ability::when_dies(
            Effect::put_onto_battlefield_transformed(Objects::This, PlayerRef::OwnerOfThis, None)
                .tapped(),
        )
        .with_text("When Ojer Kaslem dies, return it to the battlefield tapped and transformed under its owner's control."),
    )
    .with_back_face(
        CardDefinition::land(
            OJER_KASLEM_DEEPEST_GROWTH_TEMPLE_OF_CULTIVATION,
            "Temple of Cultivation",
        )
        .with_ability(Ability::tap_for_mana(ManaType::Green))
        .with_ability(temple_transform(
            "{2}{G}",
            control_at_least(ObjectFilter::permanent(), 10),
            "{2}{G}, {T}: Transform this land. Activate only if you control ten or more permanents and only as a sorcery.",
        )),
    )
}
