use crate::helpers::*;
use crate::ids::MONDO_GECKO;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Aggregate, Amount, CharacteristicChanges, Effect, Objects, PlayerRef,
};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Mondo Gecko: {1}, Discard a card: Until end of turn, Mondo Gecko becomes the color of your choice and gains hexproof from that color.
// Whenever Mondo Gecko deals combat damage to a player, draw a card for each color among permanents you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MONDO_GECKO, "Mondo Gecko", "{1}{U}{U}", &["Lizard", "Mutant"], 2, 3)
        .legendary()
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::DiscardMatching(ObjectFilter::card_in_hand())],
                vec![],
                Effect::seq(vec![
                    Effect::ChooseColor,
                    // Rules 608.2d / 611.2c: the color chosen is fixed into
                    // both, so a later activation doesn't change this one.
                    Effect::Continuous {
                        what: Objects::This,
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            set_chosen_color: true,
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    },
                    Effect::gain_ability(
                        Objects::This,
                        Ability::HexproofFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
                    ),
                ]),
            )
            .with_text("{1}, Discard a card: Until end of turn, Mondo Gecko becomes the color of your choice and gains hexproof from that color."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Aggregate {
                        over: Objects::Matching(ObjectFilter::permanent().you_control()),
                        what: Aggregate::DistinctColors,
                    },
                },
            )
            .with_text("Whenever Mondo Gecko deals combat damage to a player, draw a card for each color among permanents you control."),
        )
}
