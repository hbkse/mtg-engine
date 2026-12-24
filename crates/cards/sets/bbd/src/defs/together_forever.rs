use crate::helpers::mana;
use crate::ids::TOGETHER_FOREVER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Together Forever: When this enchantment enters, support 2. (Put a +1/+1 counter on each of up to two target creatures.)
// {1}: Choose target creature with a counter on it. When that creature dies this turn, return that card to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TOGETHER_FOREVER, "Together Forever", "{W}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                TargetSpec::support(2, false),
                Effect::support(2),
            )
            .with_text("When this enchantment enters, support 2."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}")],
                vec![TargetSpec::object(
                    ObjectFilter::creature().with_any_counter(),
                )],
                // Rules 603.6c / 603.7c: the card it becomes in the graveyard.
                Effect::delayed(
                    DelayedAt::LeavesBattlefield {
                        target: Objects::Target(0),
                        to_graveyard: true,
                        to_exile: false,
                        elsewhere: false,
                    },
                    Effect::ReturnToHand(Objects::Triggering),
                )
                .this_turn(),
            )
            .with_text("{1}: Choose target creature with a counter on it. When that creature dies this turn, return that card to its owner's hand."),
        )
}
