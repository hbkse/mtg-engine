use crate::helpers::*;
use crate::ids::DESCENDANTS_FURY;
use mtg_engine_core::Name;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Descendants' Fury: Whenever one or more creatures you control deal combat damage to a player, you may sacrifice one of them. If you do, reveal cards from the top of your library until you reveal a creature card that shares a creature type with the sacrificed creature. Put that card onto the battlefield and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DESCENDANTS_FURY, "Descendants' Fury", "{3}{R}").with_ability(
        // Rules 510.2, 603.2c: once for each player dealt the damage; the
        // creatures that dealt it are `Name::GROUP` ("one of them").
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::RecipientDealtDamage)
                    .source(creatures_you_control())
                    .with(EventPredicate::Combat(true))
                    .by(Who::Any),
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent().among(Objects::Called(Name::GROUP)),
                },
                // Rule 608.2h: its types as it last existed.
                then: Some(Box::new(Effect::RevealUntil {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .shares(
                            SharedQuality::CreatureType,
                            ObjectFilter::permanent().among(Objects::Called(Name::PAID)),
                        ),
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    count: None,
                    choose: None,
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever one or more creatures you control deal combat damage to a player, you may sacrifice one of them. If you do, reveal cards from the top of your library until you reveal a creature card that shares a creature type with the sacrificed creature. Put that card onto the battlefield and the rest on the bottom of your library in a random order."),
    )
}
