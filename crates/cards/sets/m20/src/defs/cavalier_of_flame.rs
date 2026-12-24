use crate::helpers::*;
use crate::ids::CAVALIER_OF_FLAME;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Cavalier of Flame: {1}{R}: Creatures you control get +1/+0 and gain haste until end of turn.
// When this creature enters, discard any number of cards, then draw that many cards.
// When this creature dies, it deals X damage to each opponent and each planeswalker they control, where X is the number of land cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAVALIER_OF_FLAME,
        "Cavalier of Flame",
        "{2}{R}{R}{R}",
        &["Elemental", "Knight"],
        6,
        5,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}")],
            vec![],
            Effect::seq(vec![
                pump_team(1, 0),
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Haste),
            ]),
        )
        .with_text("{1}{R}: Creatures you control get +1/+0 and gain haste until end of turn."),
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::DiscardAnyNumber {
                player: PlayerRef::Controller,
                max: None,
            }.named("discarded"),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::named("discarded"),
            },
        ]))
        .with_text("When this creature enters, discard any number of cards, then draw that many cards."),
    )
    .with_ability(
        Ability::when_dies(Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Several(vec![
                DamageTo::Players(PlayerRef::EachOpponent),
                DamageTo::Each(planeswalker().opponent_controls()),
            ]),
            amount: count(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Land)
                    .you_control(),
            ),
        })
        .with_text("When this creature dies, it deals X damage to each opponent and each planeswalker they control, where X is the number of land cards in your graveyard."),
    )
}
