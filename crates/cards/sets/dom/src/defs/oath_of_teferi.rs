use crate::helpers::*;
use crate::ids::OATH_OF_TEFERI;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Oath of Teferi: When Oath of Teferi enters, exile another target permanent you control. Return it to the battlefield under its owner's control at the beginning of the next end step.
// You may activate the loyalty abilities of planeswalkers you control twice each turn rather than only once.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OATH_OF_TEFERI, "Oath of Teferi", "{3}{W}{U}")
        .legendary()
        .with_ability(
            Ability::triggered(
                mtg_engine_core::ability::Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent().you_control().other(),
                )],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    at_next_end_step(Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    }),
                ]),
            )
            .with_text("When Oath of Teferi enters, exile another target permanent you control. Return it to the battlefield under its owner's control at the beginning of the next end step."),
        )
        .with_ability(Ability::Static(StaticAbility::LoyaltyActivationsEachTurn {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Planeswalker)
                .you_control(),
            times: 2,
        }))
}
