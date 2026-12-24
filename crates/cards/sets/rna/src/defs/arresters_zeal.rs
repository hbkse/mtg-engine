use crate::helpers::*;
use crate::ids::ARRESTERS_ZEAL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Arrester's Zeal: Target creature gets +2/+2 until end of turn.
// Addendum — If you cast this spell during your main phase, that creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ARRESTERS_ZEAL, "Arrester's Zeal", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::when(
                addendum(),
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            ),
        ]),
    )
}
