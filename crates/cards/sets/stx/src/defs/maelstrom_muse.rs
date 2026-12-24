use crate::helpers::*;
use crate::ids::MAELSTROM_MUSE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};

// Maelstrom Muse: Flying
// Whenever this creature attacks, the next instant or sorcery spell you cast this turn costs {X} less to cast, where X is this creature's power as this ability resolves.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAELSTROM_MUSE,
        "Maelstrom Muse",
        "{1}{U}{U/R}{R}",
        &["Djinn", "Wizard"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            // Rules 608.2h / 611.2f: X is fixed as the ability resolves.
            Effect::NextSpellThisTurn {
                spells: instant_or_sorcery_spell(),
                ability: Box::new(Ability::CostsLessBy(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                })),
            },
        )
        .with_text("Whenever this creature attacks, the next instant or sorcery spell you cast this turn costs {X} less to cast, where X is this creature's power as this ability resolves."),
    )
}
