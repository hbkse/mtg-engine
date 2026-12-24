use crate::helpers::*;
use crate::ids::PHARAOH_RAMA_TUT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Pharaoh Rama-Tut: Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// Whenever you cast a noncreature spell, Pharaoh Rama-Tut connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHARAOH_RAMA_TUT,
        "Pharaoh Rama-Tut",
        "{4}{U}",
        &["Human", "Noble", "Villain"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            Effect::connive(),
        )
        .with_text("Whenever you cast a noncreature spell, Pharaoh Rama-Tut connives."),
    )
}
