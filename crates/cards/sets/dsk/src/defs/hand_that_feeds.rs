use crate::helpers::*;
use crate::ids::HAND_THAT_FEEDS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Hand That Feeds: Delirium — Whenever this creature attacks while there are four or more card types among cards in your graveyard, it gets +2/+0 and gains menace until end of turn. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(HAND_THAT_FEEDS, "Hand That Feeds", "{1}{R}", &["Mutant"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::While {
                    trigger: Box::new(Trigger::this_attacks()),
                    condition: delirium(),
                },
                vec![],
                Effect::seq(vec![
                    Effect::pump_self(2, 0),
                    Effect::gain_keyword(Objects::This, Keyword::Menace),
                ]),
            )
            .with_text("Delirium — Whenever this creature attacks while there are four or more card types among cards in your graveyard, it gets +2/+0 and gains menace until end of turn."),
        )
}
