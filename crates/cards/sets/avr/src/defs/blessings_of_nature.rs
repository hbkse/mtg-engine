use crate::ids::BLESSINGS_OF_NATURE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Blessings of Nature: Distribute four +1/+1 counters among any number of target creatures.
// Miracle {G} (You may cast this card for its miracle cost when you draw it if it's the first card you drew this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BLESSINGS_OF_NATURE, "Blessings of Nature", "{4}{G}")
        .with_ability(Ability::miracle("{G}"))
        .spell(
            vec![TargetSpec::creature().divided(4)],
            Effect::PutCounters {
                on: Objects::EachTarget,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Listings,
            },
        )
}
