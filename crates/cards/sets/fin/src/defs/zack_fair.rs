use crate::helpers::*;
use crate::ids::ZACK_FAIR;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Zack Fair: Zack Fair enters with a +1/+1 counter on it.
// {1}, Sacrifice Zack Fair: Target creature you control gains indestructible until end of turn. Put Zack Fair's counters on that creature and attach an Equipment that was attached to Zack Fair to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZACK_FAIR, "Zack Fair", "{W}", &["Human", "Soldier"], 0, 1)
        .legendary()
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::SacrificeThis],
                vec![TargetSpec::creature().you_control()],
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
                    // Rule 608.2h: its counters as it last existed.
                    Effect::PutItsCounters {
                        from: Objects::This,
                        on: Objects::Target(0),
                    },
                    // Rule 603.10a: an Equipment attached to it as it last
                    // existed on the battlefield, still on the battlefield.
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::permanent()
                            .subtype("Equipment")
                            .was_attached_to_this(),
                        1,
                    ).named("chosen"),
                    Effect::Attach {
                        what: Objects::named("chosen"),
                        to: Objects::Target(0),
                    },
                ]),
            )
            .with_text("{1}, Sacrifice Zack Fair: Target creature you control gains indestructible until end of turn. Put Zack Fair's counters on that creature and attach an Equipment that was attached to Zack Fair to that creature."),
        )
}
