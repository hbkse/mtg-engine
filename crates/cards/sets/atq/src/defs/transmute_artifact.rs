use crate::ids::TRANSMUTE_ARTIFACT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, Condition, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Transmute Artifact: Sacrifice an artifact. If you do, search your library for an artifact card. If that card's mana value is less than or equal to the sacrificed artifact's mana value, put it onto the battlefield. If it's greater, you may pay {X}, where X is the difference. If you do, put it onto the battlefield. If you don't, put it into its owner's graveyard. Then shuffle.
pub fn card() -> CardDefinition {
    let mana_value = |name: &'static str| Amount::Quantity {
        of: Objects::named(name),
        what: Quantity::ManaValue,
    };
    let put = || Effect::put_onto_battlefield(Objects::named("found"));
    let found = |filter: ObjectFilter| Condition::Matches {
        what: Objects::named("found"),
        filter,
    };
    CardDefinition::sorcery(TRANSMUTE_ARTIFACT, "Transmute Artifact", "{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::permanent().with_type(CardType::Artifact),
                count: Amount::Fixed(1),
            }
            .named("sacrificed"),
            Effect::when(
                Condition::Matches {
                    what: Objects::named("sacrificed"),
                    filter: ObjectFilter::in_zone(FilterZone::Any),
                },
                Effect::seq(vec![
                    Effect::Search {
                        shuffle: false,
                        filter: ObjectFilter::card_in_library().with_type(CardType::Artifact),
                        max: Amount::Fixed(1),
                        together: vec![],
                        destination: CardDestination::Stay,
                    }
                    .named("found"),
                    Effect::if_else(
                        found(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .max_mana_value_amount(mana_value("sacrificed")),
                        ),
                        put(),
                        Effect::when(
                            found(ObjectFilter::in_zone(FilterZone::Any)),
                            Effect::PayOrElse {
                                payer: PlayerRef::Controller,
                                cost: ResolutionCost::ManaAmount {
                                    amount: Amount::Minus(
                                        Box::new(mana_value("found")),
                                        Box::new(mana_value("sacrificed")),
                                    ),
                                },
                                then: Some(Box::new(put())),
                                otherwise: Some(Box::new(Effect::PutIntoGraveyard(
                                    Objects::named("found"),
                                ))),
                            },
                        ),
                    ),
                    Effect::Shuffle {
                        player: PlayerRef::Controller,
                    },
                ]),
            ),
        ]),
    )
}
