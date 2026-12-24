use crate::helpers::*;
use crate::ids::ASCETICISM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Asceticism: Creatures you control have hexproof.
// {1}{G}: Regenerate target creature. (The next time it would be destroyed this turn, instead tap it, remove it from combat, and heal all damage on it.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ASCETICISM, "Asceticism", "{3}{G}{G}")
        .with_ability(Ability::grant(creatures_you_control(), Keyword::Hexproof))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{G}")],
                vec![TargetSpec::creature()],
                Effect::regenerate(Objects::Target(0)),
            )
            .with_text("{1}{G}: Regenerate target creature. (The next time it would be destroyed this turn, instead tap it, remove it from combat, and heal all damage on it.)"),
        )
}
