use crate::helpers::*;
use crate::ids::WARPING_WAIL;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Warping Wail: Choose one —
// • Exile target creature with power or toughness 1 or less.
// • Counter target sorcery spell.
// • Create a 1/1 colorless Eldrazi Scion creature token. It has "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::instant(WARPING_WAIL, "Warping Wail", "{1}{C}").modal(vec![
        (
            vec![TargetSpec::object(ObjectFilter::creature().any_of(vec![
                ObjectFilter::creature().max_power(1),
                ObjectFilter::creature().max_toughness(1),
            ]))],
            Effect::exile(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::spell().with_type(CardType::Sorcery),
            )],
            Effect::counter(0),
        ),
        (
            vec![],
            Effect::create_tokens(token("ogw", token_ids::ELDRAZI_SCION), 1),
        ),
    ])
}
