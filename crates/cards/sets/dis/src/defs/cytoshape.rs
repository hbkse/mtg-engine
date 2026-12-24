use crate::ids::CYTOSHAPE;
use mtg_engine_core::ability::CopyExceptions;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cytoshape: Choose a nonlegendary creature on the battlefield. Target creature becomes a copy of that creature until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CYTOSHAPE, "Cytoshape", "{1}{G}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            // Rule 608.2d: chosen as it resolves, not targeted.
            Effect::choose_objects(
                PlayerRef::Controller,
                ObjectFilter::creature().not_supertype(Supertype::Legendary),
                1,
            )
            .named("chosen"),
            Effect::BecomeCopy {
                what: Objects::Target(0),
                of: Objects::named("chosen"),
                except: CopyExceptions::default(),
                keep_this_ability: false,
                until_end_of_turn: true,
            },
        ]),
    )
}
