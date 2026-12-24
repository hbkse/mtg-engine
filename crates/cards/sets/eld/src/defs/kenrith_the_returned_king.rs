use crate::helpers::*;
use crate::ids::KENRITH_THE_RETURNED_KING;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kenrith, the Returned King: {R}: All creatures gain trample and haste until end of turn.
// {1}{G}: Put a +1/+1 counter on target creature.
// {2}{W}: Target player gains 5 life.
// {3}{U}: Target player draws a card.
// {4}{B}: Put target creature card from a graveyard onto the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KENRITH_THE_RETURNED_KING,
        "Kenrith, the Returned King",
        "{4}{W}",
        &["Human", "Noble"],
        5,
        5,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Matching(ObjectFilter::creature()), Keyword::Trample),
                Effect::gain_keyword(Objects::Matching(ObjectFilter::creature()), Keyword::Haste),
            ]),
        )
        .with_text("{R}: All creatures gain trample and haste until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}")],
            vec![TargetSpec::creature()],
            plus_one_counter_on(Objects::Target(0)),
        )
        .with_text("{1}{G}: Put a +1/+1 counter on target creature."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}")],
            vec![TargetSpec::player()],
            Effect::GainLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(5),
            },
        )
        .with_text("{2}{W}: Target player gains 5 life."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{U}")],
            vec![TargetSpec::player()],
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(1),
            },
        )
        .with_text("{3}{U}: Target player draws a card."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}{B}")],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .for_any_player()
                    .with_type(mtg_engine_core::card::CardType::Creature),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: true,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        )
        .with_text("{4}{B}: Put target creature card from a graveyard onto the battlefield under its owner's control."),
    )
}
