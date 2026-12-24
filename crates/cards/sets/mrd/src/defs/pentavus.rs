use crate::helpers::*;
use crate::ids::PENTAVUS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Pentavus: This creature enters with five +1/+1 counters on it.
// {1}, Remove a +1/+1 counter from this creature: Create a 1/1 colorless Pentavite artifact creature token with flying.
// {1}, Sacrifice a Pentavite: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PENTAVUS, "Pentavus", "{7}", &["Construct"], 0, 0)
        .also_type(Artifact)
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
                    Cost::RemoveCounters {
                        counter: CounterKind::PlusOnePlusOne,
                        count: 1,
                    },
                ],
                vec![],
                Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(token("m12", token_ids::PENTAVITE)),
                    count: Amount::Fixed(1),
                    tapped: false,
                    counters: vec![],
                    attached_to: None,
                },
            )
            .with_text("{1}, Remove a +1/+1 counter from this creature: Create a 1/1 colorless Pentavite artifact creature token with flying."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Pentavite")),
                ],
                vec![],
                plus_one_counter(Objects::This),
            )
            .with_text("{1}, Sacrifice a Pentavite: Put a +1/+1 counter on this creature."),
        )
}
