use crate::ids::AMPED_RAPTOR;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, Condition, Effect, ExileUntil, Objects, OfferedCost, PlayerRef, Quantity,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Amped Raptor: First strike
// When this creature enters, you get {E}{E} (two energy counters). Then if you cast it from your hand, exile cards from the top of your library until you exile a nonland card. You may cast that card by paying an amount of {E} equal to its mana value rather than paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AMPED_RAPTOR, "Amped Raptor", "{1}{R}", &["Dinosaur"], 2, 1)
        .with_keywords(&[Keyword::FirstStrike])
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::energy(PlayerRef::Controller, 2),
                Effect::when(
                    Condition::CastFromHand,
                    Effect::seq(vec![
                        Effect::ExileFromTopUntil {
                            player: PlayerRef::Controller,
                            until: ExileUntil::Matching(
                                ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land),
                            ),
                            with_source: false,
                        }
                        .named("exiled"),
                        // Rules 118.9 / 608.2g: an alternative cost the effect
                        // offers, cast as it resolves.
                        Effect::CastIfAble {
                            less: 0,
                            what: Objects::Matching(
                                ObjectFilter::card_in_exile()
                                    .among(Objects::named("exiled"))
                                    .not_type(CardType::Land),
                            ),
                            player: PlayerRef::Controller,
                            free: false,
                            optional: true,
                            exiled_instead_of_graveyard: false,
                            cost: Some(OfferedCost::rather_than_mana_cost(vec![
                                Cost::PayEnergyAmount(Amount::Quantity {
                                    of: Objects::This,
                                    what: Quantity::ManaValue,
                                }),
                            ])),
                            any_mana: false,
                            transformed: false,
                            face_down: false,
                            spell_max_mana_value: None,
                            spells: None,
                        },
                    ]),
                ),
            ]))
            .with_text("When this creature enters, you get {E}{E} (two energy counters). Then if you cast it from your hand, exile cards from the top of your library until you exile a nonland card. You may cast that card by paying an amount of {E} equal to its mana value rather than paying its mana cost."),
        )
}
