use crate::ids::MEDOMAIS_PROPHECY;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Medomai's Prophecy: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I — Scry 2.
// II — Choose a card name.
// III — When you cast a spell with the chosen name for the first time this turn, draw two cards.
// IV — Look at the top card of each player's library.
pub fn card() -> CardDefinition {
    CardDefinition::saga(MEDOMAIS_PROPHECY, "Medomai's Prophecy", "{1}{U}")
        .with_ability(
            Ability::chapter(&[1], vec![], Effect::scry(2)).with_text("I — Scry 2."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::ChooseCardName(EnterChoiceKind::CardName),
            )
            .with_text("II — Choose a card name."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::Delayed {
                    at: mtg_engine_core::state::DelayedAt::YouNextCast(
                        ObjectFilter::spell().chosen_name(),
                    ),
                    effect: Box::new(Effect::draw(2)),
                    targets: vec![],
                    this_turn: true,
                },
            )
            .with_text("III — When you cast a spell with the chosen name for the first time this turn, draw two cards."),
        )
        .with_ability(
            Ability::chapter(
                &[4],
                vec![],
                Effect::LookAt {
                    what: Objects::TopOfLibrary {
                        of: PlayerRef::EachPlayer,
                        count: Box::new(Amount::Fixed(1)),
                    },
                    player: PlayerRef::Controller,
                },
            )
            .with_text("IV — Look at the top card of each player's library."),
        )
}
