use crate::helpers::*;
use crate::ids::HUNGRY_LYNX;
use crate::token_ids::RAT_1_1_BLACK_DEATHTOUCH;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Hungry Lynx: Cats you control have protection from Rats. (They can't be blocked, targeted, or dealt damage by Rats.)
// At the beginning of your end step, target opponent creates a 1/1 black Rat creature token with deathtouch.
// Whenever a Rat dies, put a +1/+1 counter on each Cat you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HUNGRY_LYNX, "Hungry Lynx", "{1}{G}", &["Cat"], 2, 2)
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: of_type("Cat").you_control(),
            ability: Box::new(Ability::ProtectionFrom(
                ObjectFilter::in_zone(FilterZone::Any).subtype("Rat"),
            )),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![TargetSpec::opponent()],
                Effect::create_tokens_for(
                    PlayerRef::Target(0),
                    token("c17", RAT_1_1_BLACK_DEATHTOUCH),
                    Amount::Fixed(1),
                ),
            )
            .with_text("At the beginning of your end step, target opponent creates a 1/1 black Rat creature token with deathtouch."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::dies(of_type("Rat")),
                vec![],
                put_counters(
                    Objects::Matching(of_type("Cat").you_control()),
                    CounterKind::PlusOnePlusOne,
                    1,
                ),
            )
            .with_text("Whenever a Rat dies, put a +1/+1 counter on each Cat you control."),
        )
}
