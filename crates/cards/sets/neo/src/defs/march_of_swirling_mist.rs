use crate::ids::MARCH_OF_SWIRLING_MIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// March of Swirling Mist: As an additional cost to cast this spell, you may exile any number of blue cards from your hand. This spell costs {2} less to cast for each card exiled this way.
// Up to X target creatures phase out. (While they're phased out, they're treated as though they don't exist. Each one phases in before its controller untaps during their next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(MARCH_OF_SWIRLING_MIST, "March of Swirling Mist", "{X}{U}")
        // Rules 601.2b / 601.2f: the cards exiled reduce the total cost.
        .with_ability(Ability::AdditionalCost(Cost::ExileAnyNumber {
            filter: ObjectFilter::card_in_hand().you_own().color(Color::Blue),
            together: vec![],
        }))
        .with_ability(Ability::CostsLessBy(Amount::Scaled(
            Box::new(Amount::Aggregate {
                over: Objects::PaidForCost,
                what: Aggregate::Count,
            }),
            2,
        )))
        .spell(
            vec![TargetSpec::creature().up_to_x()],
            // Rule 702.26: phasing out.
            Effect::PhaseOut {
                what: Objects::EachTarget,
                cant_phase_in: None,
            },
        )
}
