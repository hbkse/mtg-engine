use crate::helpers::*;
use crate::ids::MERCURIAL_GEISTS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Mercurial Geists: Flying
// Whenever you cast an instant or sorcery spell, this creature gets +3/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MERCURIAL_GEISTS, "Mercurial Geists", "{2}{U}{R}", &["Spirit"], 1, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                you_cast_instant_or_sorcery(),
                vec![],
                Effect::pump_self(3, 0),
            )
            .with_text("Whenever you cast an instant or sorcery spell, this creature gets +3/+0 until end of turn."),
        )
}
