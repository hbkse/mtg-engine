use crate::helpers::*;
use crate::ids::THE_WAR_GAMES;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ForAsLongAs, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// The War Games: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I — Each player creates three tapped 1/1 white Warrior creature tokens. The tokens are goaded for as long as this Saga remains on the battlefield.
// II, III — Put a +1/+1 counter on each Warrior creature.
// IV — You may exile a nontoken creature you control. When you do, exile all Warriors.
pub fn card() -> CardDefinition {
    let nontoken = || creatures_you_control().token(false);
    CardDefinition::saga(THE_WAR_GAMES, "The War Games", "{2}{W}{W}")
    .with_ability(
        Ability::chapter(
            &[1],
            vec![],
            Effect::seq(vec![
                Effect::create_tokens_for(
                    PlayerRef::EachPlayer,
                    token("who", token_ids::WARRIOR_1_1_WHITE),
                    Amount::Fixed(3),
                )
                .tapped()
                .named("created"),
                Effect::goaded_for(Objects::named("created"), |goaded| Effect::ForAsLongAs {
                    condition: ForAsLongAs::SourceRemainsOnBattlefield,
                    effect: Box::new(goaded),
                }),
            ]),
        )
        .with_text("I — Each player creates three tapped 1/1 white Warrior creature tokens. The tokens are goaded for as long as this Saga remains on the battlefield."),
    )
    .with_ability(
        Ability::chapter(
            &[2, 3],
            vec![],
            put_counters(
                Objects::Matching(ObjectFilter::creature().subtype("Warrior")),
                CounterKind::PlusOnePlusOne,
                1,
            ),
        )
        .with_text("II, III — Put a +1/+1 counter on each Warrior creature."),
    )
    .with_ability(
        Ability::chapter(
            &[4],
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Perform {
                    effect: Box::new(Effect::seq(vec![
                        Effect::choose_objects(PlayerRef::Controller, nontoken(), 1)
                            .named("chosen"),
                        Effect::exile(Objects::named("chosen")),
                    ])),
                    payable: Some(you_control_one(nontoken())),
                },
                // Rule 603.12.
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![],
                    effect: Box::new(Effect::exile(Objects::Matching(
                        ObjectFilter::permanent().subtype("Warrior"),
                    ))),
                })),
                otherwise: None,
            },
        )
        .with_text("IV — You may exile a nontoken creature you control. When you do, exile all Warriors."),
    )
}
