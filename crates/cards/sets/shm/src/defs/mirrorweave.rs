use crate::ids::MIRRORWEAVE;
use mtg_engine_core::ability::CopyExceptions;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mirrorweave: Each other creature becomes a copy of target nonlegendary creature until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MIRRORWEAVE, "Mirrorweave", "{2}{W/U}{W/U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().not_supertype(Supertype::Legendary),
        )],
        Effect::BecomeCopy {
            what: Objects::Matching(ObjectFilter::creature().other_than_target(0)),
            of: Objects::Target(0),
            except: CopyExceptions::default(),
            keep_this_ability: false,
            until_end_of_turn: true,
        },
    )
}
