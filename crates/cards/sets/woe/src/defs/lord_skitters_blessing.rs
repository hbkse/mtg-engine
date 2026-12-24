use crate::helpers::*;
use crate::ids::LORD_SKITTERS_BLESSING;
use crate::token_ids::WICKED;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Lord Skitter's Blessing: When this enchantment enters, create a Wicked Role token attached to target creature you control. (Enchanted creature gets +1/+1. When this token is put into a graveyard, each opponent loses 1 life.)
// At the beginning of your draw step, if you control an enchanted creature, you lose 1 life and you draw an additional card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LORD_SKITTERS_BLESSING, "Lord Skitter's Blessing", "{1}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::creature().you_control())],
                create_role(WICKED, Objects::Target(0)),
            )
            .with_text("When this enchantment enters, create a Wicked Role token attached to target creature you control."),
        )
        .with_ability(
            // Rule 603.4: an intervening "if".
            Ability::triggered_if(
                Trigger::step_begins(Step::Draw, Who::You),
                you_control_one(creatures_you_control().enchanted(true)),
                vec![],
                Effect::seq(vec![lose(1, PlayerRef::Controller), Effect::draw(1)]),
            )
            .with_text("At the beginning of your draw step, if you control an enchanted creature, you lose 1 life and you draw an additional card."),
        )
}
