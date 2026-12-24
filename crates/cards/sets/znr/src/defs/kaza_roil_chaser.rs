use crate::helpers::*;
use crate::ids::KAZA_ROIL_CHASER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Kaza, Roil Chaser: Flying, haste
// {T}: The next instant or sorcery spell you cast this turn costs {X} less to cast, where X is the number of Wizards you control as this ability resolves.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAZA_ROIL_CHASER,
        "Kaza, Roil Chaser",
        "{U}{R}",
        &["Human", "Wizard"],
        1,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            // Rules 608.2h / 611.2f: X is fixed as the ability resolves.
            Effect::NextSpellThisTurn {
                spells: instant_or_sorcery_spell(),
                ability: Box::new(Ability::CostsLessBy(count(
                    ObjectFilter::permanent().subtype("Wizard").you_control(),
                ))),
            },
        )
        .with_text("{T}: The next instant or sorcery spell you cast this turn costs {X} less to cast, where X is the number of Wizards you control as this ability resolves."),
    )
}
