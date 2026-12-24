use crate::helpers::*;
use crate::ids::DEEPWOOD_DENIZEN;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Deepwood Denizen: Vigilance (Attacking doesn't cause this creature to tap.)
// {5}{G}, {T}: Draw a card. This ability costs {1} less to activate for each +1/+1 counter on creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEEPWOOD_DENIZEN, "Deepwood Denizen", "{2}{G}", &["Elf", "Warrior"], 3, 2)
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(
            Ability::Activated(ActivatedAbility {
                costs_less: Some(Amount::Aggregate {
                    over: Objects::Matching(creatures_you_control()),
                    what: Aggregate::TotalCounters(CounterKind::PlusOnePlusOne),
                }),
                ..ActivatedAbility::new(vec![mana("{5}{G}"), Cost::Tap], vec![], Effect::draw(1))
            })
            .with_text("{5}{G}, {T}: Draw a card. This ability costs {1} less to activate for each +1/+1 counter on creatures you control."),
        )
}
