use crate::helpers::*;
use crate::ids::EVOLVING_DOOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Evolving Door: {1}, {T}, Sacrifice a creature: Count the colors of the sacrificed creature, then search your library for a creature card that's exactly that many colors plus one. Exile that card, then shuffle. You may cast the exiled card. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(EVOLVING_DOOR, "Evolving Door", "{2}{G}").with_ability(
        Ability::activated_sorcery(
            vec![
                mana("{1}"),
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::creature().you_control()),
            ],
            vec![],
            Effect::seq(vec![
                // Rules 701.23a / 608.2h: the sacrificed creature's colors
                // as it last existed on the battlefield.
                Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::card_in_library()
                        .with_type(mtg_engine_core::card::CardType::Creature)
                        .color_count_amount(Amount::Plus(
                            Box::new(Amount::Quantity {
                                of: Objects::PaidForCost,
                                what: Quantity::ColorCount,
                            }),
                            1,
                        )),
                    max: Amount::Fixed(1),
                    together: vec![],
                    destination: CardDestination::Exile,
                }.named("found"),
                // Rule 608.2g: cast while this resolves, paying its costs.
                Effect::CastIfAble {
less: 0,
                    what: Objects::named("found"),
                    player: PlayerRef::Controller,
                    free: false,
                    optional: true,
                    exiled_instead_of_graveyard: false,
                    cost: None,
                    any_mana: false,
                    transformed: false,
                    face_down: false,
                    spell_max_mana_value: None,
                    spells: None,
                },
            ]),
        )
        .with_text("{1}, {T}, Sacrifice a creature: Count the colors of the sacrificed creature, then search your library for a creature card that's exactly that many colors plus one. Exile that card, then shuffle. You may cast the exiled card. Activate only as a sorcery."),
    )
}
