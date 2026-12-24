use crate::ids::FORM_OF_THE_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Form of the Dragon: At the beginning of your upkeep, this enchantment deals 5 damage to any target.
// At the beginning of each end step, your life total becomes 5.
// Creatures without flying can't attack you.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FORM_OF_THE_DRAGON, "Form of the Dragon", "{4}{R}{R}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![TargetSpec::any_target()],
                Effect::damage(5, 0),
            )
            .with_text(
                "At the beginning of your upkeep, this enchantment deals 5 damage to any target.",
            ),
        )
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::End, Who::Any),
                vec![],
                // Rule 119.5: setting a life total.
                Effect::SetLifeTotal {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(5),
                },
            )
            .with_text("At the beginning of each end step, your life total becomes 5."),
        )
        // Rule 508.1c: a restriction on attacking.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature().without_keyword(Flying),
            restriction: Restriction::cant_attack_player(Who::You),
        }))
}
