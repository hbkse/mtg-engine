use crate::helpers::*;
use crate::ids::EDDIE_BROCK_VENOM_LETHAL_PROTECTOR;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
    RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Eddie Brock: When Eddie Brock enters, return target creature card with mana value 1 or less from your graveyard to the battlefield.
// {3}{B}{R}{G}: Transform Eddie Brock. Activate only as a sorcery.
// // Venom, Lethal Protector: Menace, trample, haste
// Whenever Venom attacks, you may sacrifice another creature. If you do, draw X cards, then you may put a permanent card with mana value X or less from your hand onto the battlefield, where X is the sacrificed creature's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EDDIE_BROCK_VENOM_LETHAL_PROTECTOR,
        "Eddie Brock",
        "{2}{B}",
        &["Human", "Hero", "Villain"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                creature_card_in_your_graveyard().max_mana_value(1),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("When Eddie Brock enters, return target creature card with mana value 1 or less from your graveyard to the battlefield."),
    )
    .with_ability(transform_ability(
        "{3}{B}{R}{G}",
        "{3}{B}{R}{G}: Transform Eddie Brock. Activate only as a sorcery.",
    ))
    .with_modal_back_face(
        CardDefinition::creature(
            EDDIE_BROCK_VENOM_LETHAL_PROTECTOR,
            "Venom, Lethal Protector",
            "{3}{B}{R}{G}",
            &["Symbiote", "Hero", "Villain"],
            5,
            5,
        )
        .legendary()
        .with_keywords(&[Menace, Trample, Haste])
        .with_ability(
            Ability::when_attacks(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::creature().you_control().other(),
                },
                // Rule 107.3n: X is the sacrificed creature's mana value as
                // it last existed.
                then: Some(Box::new(Effect::seq(vec![
                    Effect::SetX(Amount::Quantity {
                        of: Objects::named("paid"),
                        what: Quantity::ManaValue,
                    }),
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::X,
                    },
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::HandOf(PlayerRef::Controller),
                        filter: ObjectFilter::card_in_hand()
                            .any_type(&CardType::PERMANENT_TYPES)
                            .max_mana_value_amount(Amount::X),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                ]))),
                otherwise: None,
            })
            .with_text("Whenever Venom attacks, you may sacrifice another creature. If you do, draw X cards, then you may put a permanent card with mana value X or less from your hand onto the battlefield, where X is the sacrificed creature's mana value."),
        ),
    )
}
