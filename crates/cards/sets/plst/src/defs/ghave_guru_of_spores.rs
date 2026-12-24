use crate::helpers::*;
use crate::ids::GHAVE_GURU_OF_SPORES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ghave, Guru of Spores: Ghave enters with five +1/+1 counters on it.
// {1}, Remove a +1/+1 counter from a creature you control: Create a 1/1 green Saproling creature token.
// {1}, Sacrifice a creature: Put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GHAVE_GURU_OF_SPORES, "Ghave, Guru of Spores", "{2}{W}{B}{G}", &["Fungus", "Shaman"], 0, 0)
        .legendary()
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(5),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::remove_counters_from_one(creatures_you_control(), CounterKind::PlusOnePlusOne, 1),
                ],
                vec![],
                Effect::create_tokens(token("dom", token_ids::SAPROLING), 1),
            )
            .with_text("{1}, Remove a +1/+1 counter from a creature you control: Create a 1/1 green Saproling creature token."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::SacrificeMatching(creatures_you_control()),
                ],
                vec![TargetSpec::creature()],
                plus_one_counter(Objects::Target(0)),
            )
            .with_text("{1}, Sacrifice a creature: Put a +1/+1 counter on target creature."),
        )
}
