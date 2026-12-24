use crate::helpers::*;
use crate::ids::SAWBLADE_SKINRIPPER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Menace, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sawblade Skinripper: Menace
// {2}, Sacrifice another creature or enchantment: Put a +1/+1 counter on this creature.
// At the beginning of your end step, if you sacrificed one or more permanents this turn, this creature deals that much damage to any target.
pub fn card() -> CardDefinition {
    let sacrificed = || EventFilter::new(EventKind::Sacrificed).by(Who::You);
    CardDefinition::creature(
        SAWBLADE_SKINRIPPER,
        "Sawblade Skinripper",
        "{1}{B}{R}",
        &["Human", "Assassin"],
        3,
        2,
    )
    .with_keywords(&[Menace])
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::SacrificeMatching(
                    ObjectFilter::creature()
                        .with_type(CardType::Enchantment)
                        .you_control()
                        .other(),
                ),
            ],
            vec![],
            plus_one(Objects::This, 1),
        )
        .with_text("{2}, Sacrifice another creature or enchantment: Put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::happened_this_turn(sacrificed()),
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::CountEvents {
                    event: sacrificed(),
                    window: Window::ThisTurn,
                },
            },
        )
        .with_text("At the beginning of your end step, if you sacrificed one or more permanents this turn, this creature deals that much damage to any target."),
    )
}
