use crate::helpers::*;
use crate::ids::SYNCHRONIZED_CHARGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword::{Trample, Vigilance};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Synchronized Charge: Distribute two +1/+1 counters among one or two target creatures you control. Creatures you control with counters on them gain vigilance and trample until end of turn.
// Harmonize {4}{G} (You may cast this card from your graveyard for its harmonize cost. You may tap a creature you control to reduce that cost by {X}, where X is its power. Then exile this spell.)
pub fn card() -> CardDefinition {
    let with_counters = || Objects::Matching(creatures_you_control().with_any_counter());
    CardDefinition::sorcery(SYNCHRONIZED_CHARGE, "Synchronized Charge", "{1}{G}")
        .spell(
            vec![TargetSpec::object(creatures_you_control()).divided_among_at_most(2, 2)],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::EachTarget,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Listings,
                },
                Effect::gain_keyword(with_counters(), Vigilance),
                Effect::gain_keyword(with_counters(), Trample),
            ]),
        )
        .with_ability(Ability::harmonize("{4}{G}"))
}
