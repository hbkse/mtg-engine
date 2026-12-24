use crate::helpers::*;
use crate::ids::PALACE_SIEGE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Palace Siege: As this enchantment enters, choose Khans or Dragons.
// • Khans — At the beginning of your upkeep, return target creature card from your graveyard to your hand.
// • Dragons — At the beginning of your upkeep, each opponent loses 2 life and you gain 2 life.
// Rule 614.12c: "[Anchor word] — [ability]" means "as long as [anchor word]
// was chosen, this permanent has [ability]".
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PALACE_SIEGE, "Palace Siege", "{3}{B}{B}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::AnchorWord))
        .with_ability(Ability::as_long_as(
            Condition::AnchorWordChosen(0),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(
                    Ability::triggered(
                        Trigger::step_begins(Step::Upkeep, Who::You),
                        vec![TargetSpec::object(creature_card_in_your_graveyard())],
                        Effect::ReturnToHand(Objects::Target(0)),
                    )
                    .with_text("At the beginning of your upkeep, return target creature card from your graveyard to your hand."),
                ),
            },
        ))
        .with_ability(Ability::as_long_as(
            Condition::AnchorWordChosen(1),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(
                    Ability::triggered(
                        Trigger::step_begins(Step::Upkeep, Who::You),
                        vec![],
                        drain(2),
                    )
                    .with_text("At the beginning of your upkeep, each opponent loses 2 life and you gain 2 life."),
                ),
            },
        ))
}
