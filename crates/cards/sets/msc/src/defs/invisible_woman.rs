use crate::helpers::*;
use crate::ids::INVISIBLE_WOMAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Invisible Woman: At the beginning of combat on your turn, if you've cast a noncreature spell this turn, create a 0/3 colorless Wall creature token with defender and reach.
// Whenever you attack, you may pay {R}{G}{W}{U}. When you do, target creature gets +1/+0 until end of turn for each creature you control and can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INVISIBLE_WOMAN,
        "Invisible Woman",
        "{2}{W}",
        &["Human", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            Condition::happened_this_turn(EventFilter::cast(Who::You, noncreature_spell())),
            vec![],
            Effect::create_tokens(token("msc", token_ids::WALL_0_3_COLORLESS), 1),
        )
        .with_text("At the beginning of combat on your turn, if you've cast a noncreature spell this turn, create a 0/3 colorless Wall creature token with defender and reach."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{R}{G}{W}{U}"),
                    life: 0,
                },
                // Rule 603.12: a reflexive trigger, its target chosen once paid.
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::creature()],
                    effect: Box::new(Effect::seq(vec![
                        // Rule 608.2h: the creatures are counted as this resolves.
                        Effect::Pump {
                            what: Objects::Target(0),
                            power: count(creatures_you_control()),
                            toughness: Amount::Fixed(0),
                        },
                        Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
                    ])),
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever you attack, you may pay {R}{G}{W}{U}. When you do, target creature gets +1/+0 until end of turn for each creature you control and can't be blocked this turn."),
    )
}
