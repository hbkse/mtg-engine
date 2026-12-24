use crate::helpers::*;
use crate::ids::KHERU_LICH_LORD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Kheru Lich Lord: At the beginning of your upkeep, you may pay {2}{B}. If you do, return a creature card at random from your graveyard to the battlefield. It gains flying, trample, and haste. Exile that card at the beginning of your next end step. If it would leave the battlefield, exile it instead of putting it anywhere else.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KHERU_LICH_LORD,
        "Kheru Lich Lord",
        "{3}{B}{G}{U}",
        &["Zombie", "Wizard"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}{B}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::ChooseAtRandom {
                        among: Objects::Matching(creature_card_in_your_graveyard()),
                        filter: creature_card_in_your_graveyard(),
                        count: 1,
                    }
                    .named("chosen"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("chosen"),
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    }
                    .named("entered"),
                    gains_keyword_indefinitely(Objects::named("entered"), Keyword::Flying),
                    gains_keyword_indefinitely(Objects::named("entered"), Keyword::Trample),
                    gains_keyword_indefinitely(Objects::named("entered"), Keyword::Haste),
                    Effect::exile_instead_of_leaving(Objects::named("entered")),
                    // Rule 603.7c: that card, fixed as the trigger is made.
                    Effect::Delayed {
                        at: mtg_engine_core::state::DelayedAt::NextTime(Box::new(
                            Trigger::your_end_step(),
                        )),
                        effect: Box::new(Effect::exile(Objects::named("entered"))),
                        targets: vec![],
                        this_turn: false,
                    },
                ]))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your upkeep, you may pay {2}{B}. If you do, return a creature card at random from your graveyard to the battlefield. It gains flying, trample, and haste. Exile that card at the beginning of your next end step. If it would leave the battlefield, exile it instead of putting it anywhere else."),
    )
}
