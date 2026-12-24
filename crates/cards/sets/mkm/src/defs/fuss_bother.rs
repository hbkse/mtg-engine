use crate::helpers::*;
use crate::ids::FUSS_BOTHER;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Fuss // Bother
// Fuss ({2}{R/W}, Instant): Put a +1/+1 counter on each attacking creature you control.
// Bother ({4}{W/U}{W/U}, Sorcery): Create three 1/1 colorless Thopter artifact creature tokens with flying. Surveil 2.
pub fn card() -> CardDefinition {
    let id = FUSS_BOTHER;
    // Rules 709.1 / 709.3b: a split card, each half with its own type line.
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Fuss", "{2}{R/W}").spell(
            vec![],
            put_counters(
                Objects::Matching(ObjectFilter::creature().you_control().attacking()),
                CounterKind::PlusOnePlusOne,
                1,
            ),
        ),
        CardDefinition::sorcery(id, "Bother", "{4}{W/U}{W/U}").spell(
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("mkm", token_ids::THOPTER_1_1_COLORLESS), 3),
                Effect::surveil(2),
            ]),
        ),
    )
}
