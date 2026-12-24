use crate::helpers::stun;
use crate::ids::CRASHING_WAVE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Crashing Wave: As an additional cost to cast this spell, waterbend {X}. (While paying a waterbend cost, you can tap your artifacts and creatures to help. Each one pays for {1}.)
// Tap up to X target creatures, then distribute three stun counters among any number of tapped creatures your opponents control. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CRASHING_WAVE, "Crashing Wave", "{U}{U}")
        .with_ability(Ability::AdditionalCost(Cost::waterbend("{X}")))
        .spell(
            vec![TargetSpec::creature().up_to_x()],
            Effect::seq(vec![
                Effect::Tap(Objects::EachTarget),
                Effect::DistributeCounters {
                    among: ObjectFilter::creature().tapped(true).opponent_controls(),
                    counter: stun(),
                    count: Amount::Fixed(3),
                },
            ]),
        )
}
