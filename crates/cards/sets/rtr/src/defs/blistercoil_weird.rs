use crate::helpers::*;
use crate::ids::BLISTERCOIL_WEIRD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Blistercoil Weird: Whenever you cast an instant or sorcery spell, this creature gets +1/+1 until end of turn. Untap it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLISTERCOIL_WEIRD, "Blistercoil Weird", "{U/R}", &["Weird"], 1, 1)
        .with_ability(
            Ability::triggered(
                you_cast_instant_or_sorcery(),
                vec![],
                Effect::seq(vec![Effect::pump_self(1, 1), Effect::Untap(Objects::This)]),
            )
            .with_text("Whenever you cast an instant or sorcery spell, this creature gets +1/+1 until end of turn. Untap it."),
        )
}
