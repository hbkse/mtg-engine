use crate::ids::RED_SUNS_ZENITH;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Red Sun's Zenith: Red Sun's Zenith deals X damage to any target. If a creature dealt damage this way would die this turn, exile it instead. Shuffle Red Sun's Zenith into its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RED_SUNS_ZENITH, "Red Sun's Zenith", "{X}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            }
            .named("damaged"),
            Effect::exile_instead_of_dying(Objects::Matching(
                ObjectFilter::creature().among(Objects::named("damaged")),
            )),
            // Rule 608.2n: the resolving spell is shuffled into its owner's
            // library instead of going to the graveyard.
            Effect::PutIntoLibrary {
                what: Objects::This,
                position: LibraryPosition::Shuffled,
            },
        ]),
    )
}
