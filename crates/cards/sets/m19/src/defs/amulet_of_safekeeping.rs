use crate::helpers::*;
use crate::ids::AMULET_OF_SAFEKEEPING;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Amulet of Safekeeping: Whenever you become the target of a spell or ability an opponent controls, counter that spell or ability unless its controller pays {1}.
// Creature tokens get -1/-0.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(AMULET_OF_SAFEKEEPING, "Amulet of Safekeeping", "{2}")
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::Targeted)
                        .with(EventPredicate::TargetPlayer(Who::You))
                        .by(Who::Opponent),
                ),
                vec![],
                // Rule 118.12: "unless its controller pays".
                Effect::PayOrElse {
                    payer: PlayerRef::Triggering,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::counter(Objects::Triggering))),
                },
            )
            .with_text("Whenever you become the target of a spell or ability an opponent controls, counter that spell or ability unless its controller pays {1}."),
        )
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::creature().token(true),
            power: Amount::Fixed(-1),
            toughness: Amount::Fixed(0),
        }))
}
