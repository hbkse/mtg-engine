use crate::ids::TYVAR_THE_BELLICOSE;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Tyvar the Bellicose: Whenever one or more Elves you control attack, they gain deathtouch until end of turn. Each creature you control has "Whenever a mana ability of this creature resolves, put a number of +1/+1 counters on it equal to the amount of mana this creature produced. This ability triggers only once each turn."
pub fn card() -> CardDefinition {
    let attacking_elves = ObjectFilter::creature()
        .subtype("Elf")
        .you_control()
        .attacking();
    CardDefinition::creature(
        TYVAR_THE_BELLICOSE,
        "Tyvar the Bellicose",
        "{2}{B}{G}",
        &["Elf", "Warrior"],
        5,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::attack(Who::You, 1),
            Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(attacking_elves.clone()),
                    what: Aggregate::Count,
                },
                n: 1,
            },
            vec![],
            Effect::gain_keyword(Objects::Matching(attacking_elves), Deathtouch),
        )
        .with_text("Whenever one or more Elves you control attack, they gain deathtouch until end of turn."),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::creature().you_control(),
        // Rule 608.2p.
        ability: Box::new(
            Ability::triggered_once_per_turn(
                Trigger::mana_ability_resolves(ObjectFilter::attached_self()),
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::EventAmount,
                },
            )
            .with_text("Whenever a mana ability of this creature resolves, put a number of +1/+1 counters on it equal to the amount of mana this creature produced. This ability triggers only once each turn."),
        ),
    }))
}
