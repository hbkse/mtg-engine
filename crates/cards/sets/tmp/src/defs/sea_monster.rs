use crate::ids::SEA_MONSTER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Sea Monster: This creature can't attack unless defending player controls an Island.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SEA_MONSTER, "Sea Monster", "{4}{U}{U}", &["Serpent"], 6, 6)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::cant_attack_unless_defending_player_controls(
                ObjectFilter::permanent().subtype("Island"),
            ),
        }))
}
