use crate::helpers::*;
use crate::ids::CRACKLING_SPELLSLINGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Crackling Spellslinger: Flash
// When this creature enters, if you cast it, the next instant or sorcery spell you cast this turn has storm. (When you cast that spell, copy it for each spell cast before it this turn. You may choose new targets for the copies.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRACKLING_SPELLSLINGER,
        "Crackling Spellslinger",
        "{3}{R}{R}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::WasCast,
            vec![],
            // Rule 611.2f.
            Effect::NextSpellThisTurn {
                spells: instant_or_sorcery_spell(),
                ability: Box::new(Ability::storm()),
            },
        )
        .with_text("When this creature enters, if you cast it, the next instant or sorcery spell you cast this turn has storm."),
    )
}
