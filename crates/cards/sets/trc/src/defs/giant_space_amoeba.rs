use crate::helpers::*;
use crate::ids::GIANT_SPACE_AMOEBA;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Giant Space Amoeba: Flying
// Whenever this creature attacks, target creature defending player controls gets -3/-0 until end of turn, then create a token that's a copy of this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIANT_SPACE_AMOEBA,
        "Giant Space Amoeba",
        "{4}{U}",
        &["Germ"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
            )],
            Effect::seq(vec![
                Effect::pump(0, -3, 0),
                token_copy(Objects::This, CopyExceptions::default()),
            ]),
        )
        .with_text("Whenever this creature attacks, target creature defending player controls gets -3/-0 until end of turn, then create a token that's a copy of this creature."),
    )
}
