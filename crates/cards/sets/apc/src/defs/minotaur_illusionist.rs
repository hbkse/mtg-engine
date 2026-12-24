use crate::helpers::*;
use crate::ids::MINOTAUR_ILLUSIONIST;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Minotaur Illusionist: {1}{U}: This creature gains shroud until end of turn. (It can't be the target of spells or abilities.)
// {R}, Sacrifice this creature: It deals damage equal to its power to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINOTAUR_ILLUSIONIST,
        "Minotaur Illusionist",
        "{3}{U}{R}",
        &["Minotaur", "Wizard"],
        3,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Shroud),
        )
        .with_text("{1}{U}: This creature gains shroud until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            // Rule 608.2h: its power as it last existed on the battlefield.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            },
        )
        .with_text(
            "{R}, Sacrifice this creature: It deals damage equal to its power to target creature.",
        ),
    )
}
