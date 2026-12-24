use crate::ids::SEASON_OF_THE_WITCH;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{EventRole, ObjectFilter};
use mtg_engine_core::turn::Step;

// Season of the Witch: At the beginning of your upkeep, sacrifice this enchantment unless you pay 2 life.
// At the beginning of the end step, destroy all untapped creatures that didn't attack this turn, except for creatures that couldn't attack.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SEASON_OF_THE_WITCH, "Season of the Witch", "{B}{B}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: ManaCost::default(),
                        life: 2,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
                },
            )
            .with_text("At the beginning of your upkeep, sacrifice this enchantment unless you pay 2 life."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::End, Who::Any),
                vec![],
                Effect::Destroy(Objects::Matching(
                    ObjectFilter::creature()
                        .tapped(false)
                        .events_this_turn(
                            EventFilter::new(EventKind::DidntAttack),
                            EventRole::Object,
                        )
                        .except(ObjectFilter::creature().attacked_this_turn()),
                )),
            )
            .with_text("At the beginning of the end step, destroy all untapped creatures that didn't attack this turn, except for creatures that couldn't attack."),
        )
}
