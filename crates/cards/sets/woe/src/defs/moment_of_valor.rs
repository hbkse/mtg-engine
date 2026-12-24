use crate::ids::MOMENT_OF_VALOR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Moment of Valor: Choose one —
// • Untap target creature. It gets +1/+0 and gains indestructible until end of turn.
// • Destroy target creature with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MOMENT_OF_VALOR, "Moment of Valor", "{2}{W}").modal(vec![
        (
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Untap(Objects::Target(0)),
                Effect::pump(0, 1, 0),
                Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
            ]),
        ),
        (
            vec![TargetSpec::object(ObjectFilter::creature().min_power(4))],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
