use crate::ids::DOWN_DOWN_TO_GOBLIN_TOWN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Down, Down to Goblin-town: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I — Target opponent reveals their hand. You choose a nonland card from it. That player discards that card.
// II — Amass Goblins 1. (Put a +1/+1 counter on an Army you control. It's also a Goblin. If you don't control an Army, create a 0/0 black Goblin Army creature token first.)
// III, IV — Target opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        DOWN_DOWN_TO_GOBLIN_TOWN,
        "Down, Down to Goblin-town",
        "{2}{B}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![TargetSpec::opponent()],
            // Rule 701.9a: chosen from a hand, the card is discarded.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                min: 1,
                max: 1,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("I — Target opponent reveals their hand. You choose a nonland card from it. That player discards that card."),
    )
    .with_ability(
        Ability::chapter(&[2], vec![], Effect::amass_you("Goblin", 1))
            .with_text("II — Amass Goblins 1."),
    )
    .with_ability(
        Ability::chapter(
            &[3, 4],
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Fixed(1),
                },
                Effect::gain_life(1),
            ]),
        )
        .with_text("III, IV — Target opponent loses 1 life and you gain 1 life."),
    )
}
