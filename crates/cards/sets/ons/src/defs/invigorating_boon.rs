use crate::helpers::*;
use crate::ids::INVIGORATING_BOON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Invigorating Boon: Whenever a player cycles a card, you may put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(INVIGORATING_BOON, "Invigorating Boon", "{1}{G}").with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::Cycled)),
            vec![TargetSpec::creature()],
            may(plus_one_counter(Objects::Target(0))),
        )
        .with_text(
            "Whenever a player cycles a card, you may put a +1/+1 counter on target creature.",
        ),
    )
}
