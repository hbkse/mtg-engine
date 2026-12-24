use crate::helpers::*;
use crate::ids::COURT_OF_ARDENVALE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, TargetSpec};

pub fn card() -> CardDefinition {
    CardDefinition::enchantment(COURT_OF_ARDENVALE, "Court of Ardenvale", "{2}{W}{W}")
        .with_ability(
            Ability::when_enters(Effect::become_monarch(PlayerRef::Controller))
                .with_text("When this enchantment enters, you become the monarch."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![TargetSpec::object(
                    permanent_card(FilterZone::Graveyard)
                        .you_control()
                        .max_mana_value(3),
                )],
                Effect::if_else(
                    Condition::you_are_the_monarch(),
                    Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: false,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    },
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
            )
            .with_text("At the beginning of your upkeep, return target permanent card with mana value 3 or less from your graveyard to your hand. If you're the monarch, return that permanent card to the battlefield instead."),
        )
}
