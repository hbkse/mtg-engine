use crate::helpers::*;
use crate::ids::JADZI_ORACLE_OF_ARCAVIOS_JOURNEY_TO_THE_ORACLE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, OfferedCost, PlayerRef,
    ResolutionCost, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Jadzi, Oracle of Arcavios: Discard a card: Return Jadzi to its owner's hand.
// Magecraft — Whenever you cast or copy an instant or sorcery spell, reveal the top card of your library. If it's a nonland card, you may cast it by paying {1} rather than paying its mana cost. If it's a land card, put it onto the battlefield.
// // Journey to the Oracle: You may put any number of land cards from your hand onto the battlefield. Then if you control eight or more lands, you may discard a card. If you do, return Journey to the Oracle to its owner's hand.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        JADZI_ORACLE_OF_ARCAVIOS_JOURNEY_TO_THE_ORACLE,
        "Jadzi, Oracle of Arcavios",
        "{6}{U}{U}",
        &["Human", "Wizard"],
        5,
        5,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardCard],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("Discard a card: Return Jadzi to its owner's hand."),
    )
    .with_ability(
        Ability::triggered(
            magecraft(),
            vec![],
            Effect::seq(vec![
                Effect::Reveal(top()),
                Effect::if_else(
                    Condition::Matches {
                        what: top(),
                        filter: ObjectFilter::card_in_library().not_type(CardType::Land),
                    },
                    Effect::CastIfAble {
less: 0,
                        what: top(),
                        player: PlayerRef::Controller,
                        free: false,
                        optional: true,
                        exiled_instead_of_graveyard: false,
                        cost: Some(OfferedCost::rather_than_mana_cost(vec![mana("{1}")])),
                        any_mana: false,
                        transformed: false,
                        face_down: false,
                        spell_max_mana_value: None,
                        spells: None,
                    },
                    Effect::put_onto_battlefield(top()),
                ),
            ]),
        )
        .with_text("Magecraft — Whenever you cast or copy an instant or sorcery spell, reveal the top card of your library. If it's a nonland card, you may cast it by paying {1} rather than paying its mana cost. If it's a land card, put it onto the battlefield."),
    )
    .with_modal_back_face(
        CardDefinition::sorcery(
            JADZI_ORACLE_OF_ARCAVIOS_JOURNEY_TO_THE_ORACLE,
            "Journey to the Oracle",
            "{2}{G}{G}",
        )
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand().with_type(CardType::Land),
                    min: 0,
                    max: u32::MAX,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
                Effect::when(
                    control_at_least(ObjectFilter::permanent().with_type(CardType::Land), 8),
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::Discard { count: 1 },
                        then: Some(Box::new(Effect::ReturnToHand(Objects::This))),
                        otherwise: None,
                    },
                ),
            ]),
        ),
    )
}
