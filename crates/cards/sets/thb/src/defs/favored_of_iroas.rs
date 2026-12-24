use crate::helpers::*;
use crate::ids::FAVORED_OF_IROAS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Favored of Iroas: Constellation — Whenever an enchantment you control enters, this creature gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FAVORED_OF_IROAS,
        "Favored of Iroas",
        "{2}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            constellation(),
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::DoubleStrike),
        )
        .with_text("Constellation — Whenever an enchantment you control enters, this creature gains double strike until end of turn."),
    )
}
