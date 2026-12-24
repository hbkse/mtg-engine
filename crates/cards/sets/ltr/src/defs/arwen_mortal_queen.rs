use crate::helpers::*;
use crate::ids::ARWEN_MORTAL_QUEEN;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Arwen, Mortal Queen: Arwen enters with an indestructible counter on her.
// {1}, Remove an indestructible counter from Arwen: Another target creature gains indestructible until end of turn. Put a +1/+1 counter and a lifelink counter on that creature and a +1/+1 counter and a lifelink counter on Arwen.
pub fn card() -> CardDefinition {
    let plus_and_lifelink = |on: Objects| {
        Effect::seq(vec![
            plus_one_counter(on.clone()),
            put_counters(on, named("lifelink"), 1),
        ])
    };
    CardDefinition::creature(
        ARWEN_MORTAL_QUEEN,
        "Arwen, Mortal Queen",
        "{1}{G}{W}",
        &["Elf", "Noble"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: named("indestructible"),
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::RemoveCounters {
                    counter: named("indestructible"),
                    count: 1,
                },
            ],
            vec![TargetSpec::creature().other()],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
                plus_and_lifelink(Objects::Target(0)),
                plus_and_lifelink(Objects::This),
            ]),
        )
        .with_text("{1}, Remove an indestructible counter from Arwen: Another target creature gains indestructible until end of turn. Put a +1/+1 counter and a lifelink counter on that creature and a +1/+1 counter and a lifelink counter on Arwen."),
    )
}
