use crate::helpers::*;
use crate::ids::STORM_FORCE_OF_NATURE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Storm, Force of Nature: Flying, vigilance
// Ceaseless Tempest — Whenever Storm deals combat damage to a player, the next instant or sorcery spell you cast this turn has storm. (When you cast it, copy it for each spell cast before it this turn. You may choose new targets for the copies.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(STORM_FORCE_OF_NATURE, "Storm, Force of Nature", "{1}{G}{U}{R}", &["Mutant", "Hero"], 3, 4)
        .legendary()
        .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                // Rule 611.2f.
                Effect::NextSpellThisTurn {
                    spells: instant_or_sorcery_spell(),
                    ability: Box::new(Ability::storm()),
                },
            )
            .with_text("Ceaseless Tempest — Whenever Storm deals combat damage to a player, the next instant or sorcery spell you cast this turn has storm."),
        )
}
