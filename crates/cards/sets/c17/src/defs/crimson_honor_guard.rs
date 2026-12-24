use crate::helpers::*;
use crate::ids::CRIMSON_HONOR_GUARD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Crimson Honor Guard: Trample
// At the beginning of each player's end step, this creature deals 4 damage to that player unless they control a commander.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRIMSON_HONOR_GUARD,
        "Crimson Honor Guard",
        "{3}{R}{R}",
        &["Vampire", "Knight"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::when(
                // Rule 903.3: any player's commander; outside a Commander
                // game there is none.
                Condition::Not(Box::new(one_exists(
                    ObjectFilter::permanent()
                        .commander()
                        .controlled_by(ControllerFilter::TriggeringPlayer),
                ))),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: Amount::Fixed(4),
                },
            ),
        )
        .with_text("At the beginning of each player's end step, this creature deals 4 damage to that player unless they control a commander."),
    )
}
