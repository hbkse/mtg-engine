use crate::helpers::*;
use crate::ids::ABERRANT_MANAWURM;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Aberrant Manawurm: Trample
// Whenever you cast an instant or sorcery spell, this creature gets +X/+0 until end of turn, where X is the amount of mana spent to cast that spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ABERRANT_MANAWURM, "Aberrant Manawurm", "{3}{G}", &["Wurm"], 2, 5)
        .with_keywords(&[Trample])
        .with_ability(
            Ability::triggered(
                you_cast_instant_or_sorcery(),
                vec![],
                Effect::Pump {
                    what: Objects::This,
                    power: mana_spent_on(Objects::Triggering),
                    toughness: Amount::Fixed(0),
                },
            )
            .with_text("Whenever you cast an instant or sorcery spell, this creature gets +X/+0 until end of turn, where X is the amount of mana spent to cast that spell."),
        )
}
