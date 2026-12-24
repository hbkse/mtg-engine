use crate::ids::GODHUNTER_OCTOPUS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Godhunter Octopus: This creature can't attack unless defending player controls an enchantment or an enchanted permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GODHUNTER_OCTOPUS,
        "Godhunter Octopus",
        "{5}{U}",
        &["Octopus"],
        5,
        5,
    )
    // Rule 508.1c: checked as attackers are declared.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::cant_attack_unless_defending_player_controls(
            ObjectFilter::permanent().any_of(vec![
                ObjectFilter::permanent().with_type(CardType::Enchantment),
                ObjectFilter::permanent().enchanted(true),
            ]),
        ),
    }))
}
