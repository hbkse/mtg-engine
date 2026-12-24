use crate::ids::DIRE_FLEET_WARMONGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Dire Fleet Warmonger: At the beginning of combat on your turn, you may sacrifice another creature. If you do, this creature gets +2/+2 and gains trample until end of turn. (It can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIRE_FLEET_WARMONGER,
        "Dire Fleet Warmonger",
        "{1}{B}{R}",
        &["Orc", "Pirate"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::creature().you_control().other(),
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::pump_self(2, 2),
                    Effect::gain_keyword(Objects::This, Keyword::Trample),
                ]))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of combat on your turn, you may sacrifice another creature. If you do, this creature gets +2/+2 and gains trample until end of turn."),
    )
}
