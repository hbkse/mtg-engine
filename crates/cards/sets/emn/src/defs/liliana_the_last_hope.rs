use crate::helpers::*;
use crate::ids::LILIANA_THE_LAST_HOPE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Liliana, the Last Hope: +1: Up to one target creature gets -2/-1 until your next turn.
// −2: Mill two cards, then you may return a creature card from your graveyard to your hand.
// −7: You get an emblem with "At the beginning of your end step, create X 2/2 black Zombie creature tokens, where X is two plus the number of Zombies you control."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        LILIANA_THE_LAST_HOPE,
        "Liliana, the Last Hope",
        "{1}{B}{B}",
        "Liliana",
        3,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::creature().optional()],
            Effect::UntilYourNextTurn(Box::new(Effect::pump(0, -2, -1))),
        )
        .with_text("+1: Up to one target creature gets -2/-1 until your next turn."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(2),
                },
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Graveyard,
                    filter: creature_card_in_your_graveyard(),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        )
        .with_text("−2: Mill two cards, then you may return a creature card from your graveyard to your hand."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![Ability::triggered(
                    Trigger::your_end_step(),
                    vec![],
                    Effect::create_tokens_for(
                        PlayerRef::Controller,
                        token("emn", token_ids::ZOMBIE_2_2_BLACK),
                        Amount::Plus(
                            Box::new(count(ObjectFilter::permanent().subtype("Zombie").you_control())),
                            2,
                        ),
                    ),
                )
                .with_text("At the beginning of your end step, create X 2/2 black Zombie creature tokens, where X is two plus the number of Zombies you control.")],
            },
        )
        .with_text("−7: You get an emblem with \"At the beginning of your end step, create X 2/2 black Zombie creature tokens, where X is two plus the number of Zombies you control.\""),
    )
}
