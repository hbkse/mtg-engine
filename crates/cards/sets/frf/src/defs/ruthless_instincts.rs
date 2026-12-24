use crate::ids::RUTHLESS_INSTINCTS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ruthless Instincts: Choose one —
// • Target nonattacking creature gains reach and deathtouch until end of turn. Untap it.
// • Target attacking creature gets +2/+2 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RUTHLESS_INSTINCTS, "Ruthless Instincts", "{2}{G}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::creature().except(ObjectFilter::creature().attacking()),
            )],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Reach),
                Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
                Effect::Untap(Objects::Target(0)),
            ]),
        ),
        (
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::seq(vec![
                Effect::pump(0, 2, 2),
                Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
            ]),
        ),
    ])
}
