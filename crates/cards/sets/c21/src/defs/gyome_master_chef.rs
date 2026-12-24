use crate::helpers::*;
use crate::ids::GYOME_MASTER_CHEF;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
// Gyome, Master Chef: Trample
// At the beginning of your end step, create a number of Food tokens equal to the number of nontoken creatures you had enter the battlefield under your control this turn.
// {1}, Sacrifice a Food: Target creature gains indestructible until end of turn. Tap it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GYOME_MASTER_CHEF, "Gyome, Master Chef", "{2}{B}{G}", &["Troll", "Warlock"], 5, 3)
        .legendary()
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("c21", token_ids::FOOD),
                    // Rule 700.1: each as it entered, whatever became of it.
                    Amount::count_this_turn(
                        EventFilter::enters(ObjectFilter::creature().token(false)).by(Who::You),
                    ),
                ),
            )
            .with_text("At the beginning of your end step, create a number of Food tokens equal to the number of nontoken creatures you had enter the battlefield under your control this turn."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Food").you_control()),
                ],
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
                    Effect::Tap(Objects::Target(0)),
                ]),
            )
            .with_text("{1}, Sacrifice a Food: Target creature gains indestructible until end of turn. Tap it."),
        )
}
