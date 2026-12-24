use crate::helpers::*;
use crate::ids::ADVERSE_CONDITIONS;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Adverse Conditions: Devoid (This card has no color.)
// Tap up to two target creatures. Those creatures don't untap during their controller's next untap step. Create a 1/1 colorless Eldrazi Scion creature token. It has "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::instant(ADVERSE_CONDITIONS, "Adverse Conditions", "{3}{U}")
        .devoid()
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature()).up_to(Amount::Fixed(2))],
            Effect::seq(vec![
                Effect::Tap(Objects::EachTarget),
                Effect::doesnt_untap_during_next_untap_step(Objects::EachTarget, None),
                Effect::create_tokens(token("bfz", token_ids::ELDRAZI_SCION), 1),
            ]),
        )
}
