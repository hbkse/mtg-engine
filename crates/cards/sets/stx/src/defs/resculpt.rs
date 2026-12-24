use crate::helpers::*;
use crate::ids::RESCULPT;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Resculpt: Exile target artifact or creature. Its controller creates a 4/4 blue and red Elemental creature token.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RESCULPT, "Resculpt", "{1}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().with_type(CardType::Artifact),
        )],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            Effect::create_tokens_for(
                PlayerRef::ControllerOfTarget(0),
                token("stx", token_ids::ELEMENTAL_4_4_BLUE_RED),
                Amount::Fixed(1),
            ),
        ]),
    )
}
