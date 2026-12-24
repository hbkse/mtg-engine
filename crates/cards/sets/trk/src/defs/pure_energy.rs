use crate::ids::PURE_ENERGY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Pure Energy: Distribute two +1/+1 counters among one or two target creatures.
// Beam me up {2}{W} (You may cast this card from your graveyard for {2}{W} if you also return a creature you control to its owner's hand. Then exile this spell.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PURE_ENERGY, "Pure Energy", "{1}{W}")
        .spell(
            vec![TargetSpec::creature().divided_among_at_most(2, 2)],
            Effect::PutCounters {
                on: Objects::EachTarget,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Listings,
            },
        )
        .with_ability(Ability::beam_me_up("{2}{W}"))
}
