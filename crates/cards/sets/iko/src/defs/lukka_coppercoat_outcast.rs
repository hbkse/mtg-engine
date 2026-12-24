use crate::helpers::*;
use crate::ids::LUKKA_COPPERCOAT_OUTCAST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lukka, Coppercoat Outcast: +1: Exile the top three cards of your library. Creature cards exiled this way gain "You may cast this card from exile as long as you control a Lukka planeswalker."
// −2: Exile target creature you control, then reveal cards from the top of your library until you reveal a creature card with greater mana value. Put that card onto the battlefield and the rest on the bottom of your library in a random order.
// −7: Each creature you control deals damage equal to its power to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(LUKKA_COPPERCOAT_OUTCAST, "Lukka, Coppercoat Outcast", "{3}{R}{R}", "Lukka", 5)
        .legendary()
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(3)),
                    }).named("exiled"),
                    Effect::MayPlay {
                        what: Objects::Matching(
                            ObjectFilter::card_in_exile()
                                .with_type(CardType::Creature)
                                .among(Objects::named("exiled")),
                        ),
                        choose: None,
                        until: PlayUntil::WhileExiled,
                        free: false,
                        cast_only: true,
                        terms: PlayTerms {
                            condition: Some(you_control_one(
                                ObjectFilter::permanent()
                                    .with_type(CardType::Planeswalker)
                                    .subtype("Lukka")
                                    .you_control(),
                            )),
                            ..Default::default()
                        },
                    },
                ]),
            )
            .with_text("+1: Exile the top three cards of your library. Creature cards exiled this way gain \"You may cast this card from exile as long as you control a Lukka planeswalker.\""),
        )
        .with_ability(
            Ability::loyalty(
                -2,
                vec![TargetSpec::object(creatures_you_control())],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)),
                    Effect::RevealUntil {
                        player: PlayerRef::Controller,
                        filter: ObjectFilter::card_in_library()
                            .with_type(CardType::Creature)
                            .with(Predicate::ManaValueAmount {
                                min: Some(Box::new(Amount::Plus(
                                    Box::new(Amount::Quantity {
                                        of: Objects::Target(0),
                                        what: Quantity::ManaValue,
                                    }),
                                    1,
                                ))),
                                max: None,
                            }),
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::BottomOfLibraryRandomOrder,
                        count: None,
                        choose: None,
                    },
                ]),
            )
            .with_text("−2: Exile target creature you control, then reveal cards from the top of your library until you reveal a creature card with greater mana value. Put that card onto the battlefield and the rest on the bottom of your library in a random order."),
        )
        .with_ability(
            Ability::loyalty(
                -7,
                vec![],
                Effect::DealDamage {
                    from: Objects::Matching(creatures_you_control()),
                    to: DamageTo::Players(PlayerRef::EachOpponent),
                    amount: Amount::Quantity {
                        of: Objects::DamageSource,
                        what: Quantity::Power,
                    },
                },
            )
            .with_text("−7: Each creature you control deals damage equal to its power to each opponent."),
        )
}
