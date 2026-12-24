use crate::ids::BISMUTH_MINDRENDER;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, Effect, ExileUntil, Objects, OfferedCost, PlayerRef, Quantity,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Bismuth Mindrender: Devoid (This card has no color.)
// Menace
// Whenever this creature deals combat damage to a player, that player exiles cards from the top of their library until they exile a nonland card. You may cast that card by paying life equal to the spell's mana value rather than paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BISMUTH_MINDRENDER,
        "Bismuth Mindrender",
        "{3}{B}",
        &["Eldrazi"],
        4,
        3,
    )
    .devoid()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::ExileFromTopUntil {
                    player: PlayerRef::Triggering,
                    until: ExileUntil::Matching(
                        ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land),
                    ),
                    with_source: false,
                }
                .named("exiled"),
                // Rules 118.9 / 608.2g: an alternative cost the effect
                // offers, the spell cast as this resolves.
                Effect::CastIfAble {
                    what: Objects::Matching(
                        ObjectFilter::card_in_exile()
                            .among(Objects::named("exiled"))
                            .not_type(CardType::Land),
                    ),
                    player: PlayerRef::Controller,
                    free: false,
                    optional: true,
                    exiled_instead_of_graveyard: false,
                    // Rule 202.3: the mana value of the spell being cast.
                    cost: Some(OfferedCost::rather_than_mana_cost(vec![
                        Cost::PayLifeAmount(Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::ManaValue,
                        }),
                    ])),
                    any_mana: false,
                    less: 0,
                    transformed: false,
                    face_down: false,
                    spell_max_mana_value: None,
                    spells: None,
                },
            ]),
        )
        .with_text("Whenever this creature deals combat damage to a player, that player exiles cards from the top of their library until they exile a nonland card. You may cast that card by paying life equal to the spell's mana value rather than paying its mana cost."),
    )
}
