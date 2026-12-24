use crate::helpers::*;
use crate::ids::INKLING_MASCOT;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Inkling Mascot: Repartee — Whenever you cast an instant or sorcery spell that targets a creature, this creature gains flying until end of turn. Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(INKLING_MASCOT, "Inkling Mascot", "{W}{B}", &["Inkling", "Cat"], 2, 2).with_ability(
        Ability::triggered(
            repartee(),
            vec![],
            Effect::seq(vec![Effect::gain_keyword(Objects::This, Flying), Effect::surveil(1)]),
        )
        .with_text("Repartee — Whenever you cast an instant or sorcery spell that targets a creature, this creature gains flying until end of turn. Surveil 1."),
    )
}
