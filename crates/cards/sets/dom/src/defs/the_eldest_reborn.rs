use crate::helpers::*;
use crate::ids::THE_ELDEST_REBORN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Eldest Reborn: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Each opponent sacrifices a creature or planeswalker of their choice.
// II — Each opponent discards a card.
// III — Put target creature or planeswalker card from a graveyard onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_ELDEST_REBORN, "The Eldest Reborn", "{4}{B}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachOpponent,
                    filter: creature_or_planeswalker(),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("I — Each opponent sacrifices a creature or planeswalker of their choice."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                discard_for(1, PlayerRef::EachOpponent),
            )
            .with_text("II — Each opponent discards a card."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .any_type(&[CardType::Creature, CardType::Planeswalker]),
                )],
                Effect::put_onto_battlefield(Objects::Target(0)),
            )
            .with_text("III — Put target creature or planeswalker card from a graveyard onto the battlefield under your control."),
        )
}
