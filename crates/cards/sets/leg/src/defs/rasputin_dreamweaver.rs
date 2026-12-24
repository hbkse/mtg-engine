use crate::ids::RASPUTIN_DREAMWEAVER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageShield, DamageTo, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Rasputin Dreamweaver: Rasputin enters with seven dream counters on it.
// Remove a dream counter from Rasputin: Add {C}.
// Remove a dream counter from Rasputin: Prevent the next 1 damage that would be dealt to Rasputin this turn.
// At the beginning of your upkeep, if Rasputin started the turn untapped, put a dream counter on it.
// Rasputin can't have more than seven dream counters on it.
pub fn card() -> CardDefinition {
    let remove_dream = || Cost::RemoveCounters {
        counter: dream(),
        count: 1,
    };
    CardDefinition::creature(
        RASPUTIN_DREAMWEAVER,
        "Rasputin Dreamweaver",
        "{4}{W}{U}",
        &["Human", "Wizard"],
        4,
        1,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: dream(),
        count: Amount::Fixed(7),
        condition: None,
    }))
    .with_ability(Ability::Activated(ActivatedAbility {
        mana_ability: true,
        ..ActivatedAbility::new(
            vec![remove_dream()],
            vec![],
            Effect::add_mana(ManaType::Colorless),
        )
    }))
    .with_ability(
        Ability::activated(
            vec![remove_dream()],
            vec![],
            DamageShield::to(DamageTo::Each(ObjectFilter::attached_self()))
                .next(Amount::Fixed(1))
                .effect(),
        )
        .with_text("Remove a dream counter from Rasputin: Prevent the next 1 damage that would be dealt to Rasputin this turn."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().untapped_at_turn_start(),
            },
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: dream(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of your upkeep, if Rasputin started the turn untapped, put a dream counter on it."),
    )
    .with_ability(Ability::Static(StaticAbility::MaxCounters {
        counter: dream(),
        max: 7,
    }))
}

fn dream() -> CounterKind {
    CounterKind::Named("dream".into())
}
