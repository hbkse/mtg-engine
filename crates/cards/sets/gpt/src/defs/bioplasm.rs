use crate::ids::BIOPLASM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Bioplasm: Whenever this creature attacks, exile the top card of your library. If it's a creature card, this creature gets +X/+Y until end of turn, where X is the exiled creature card's power and Y is its toughness.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BIOPLASM, "Bioplasm", "{3}{G}{G}", &["Ooze"], 4, 4).with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(1)),
            }).named("exiled"),
            Effect::when(
                Condition::Matches {
                    what: Objects::named("exiled"),
                    filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
                },
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::Quantity {
                        of: Objects::named("exiled"),
                        what: Quantity::Power,
                    },
                    toughness: Amount::Quantity {
                        of: Objects::named("exiled"),
                        what: Quantity::Toughness,
                    },
                },
            ),
        ]))
        .with_text("Whenever this creature attacks, exile the top card of your library. If it's a creature card, this creature gets +X/+Y until end of turn, where X is the exiled creature card's power and Y is its toughness."),
    )
}
