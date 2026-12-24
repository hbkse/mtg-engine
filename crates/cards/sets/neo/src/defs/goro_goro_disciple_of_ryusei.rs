use crate::helpers::*;
use crate::ids::GORO_GORO_DISCIPLE_OF_RYUSEI;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Keyword::Haste};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Goro-Goro, Disciple of Ryusei: {R}: Creatures you control gain haste until end of turn.
// {3}{R}{R}: Create a 5/5 red Dragon Spirit creature token with flying. Activate only if you control an attacking modified creature. (Equipment, Auras you control, and counters are modifications.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GORO_GORO_DISCIPLE_OF_RYUSEI,
        "Goro-Goro, Disciple of Ryusei",
        "{1}{R}",
        &["Goblin", "Samurai"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![],
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Haste),
        )
        .with_text("{R}: Creatures you control gain haste until end of turn."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            // Rule 700.9: modified.
            condition: Some(control_at_least(
                creatures_you_control().modified(true).attacking(),
                1,
            )),
            ..ActivatedAbility::new(
                vec![mana("{3}{R}{R}")],
                vec![],
                Effect::create_tokens(token("neo", token_ids::DRAGON_SPIRIT_5_5_RED), 1),
            )
        })
        .with_text("{3}{R}{R}: Create a 5/5 red Dragon Spirit creature token with flying. Activate only if you control an attacking modified creature."),
    )
}
