use crate::helpers::*;
use crate::ids::GOBLIN_GOON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Goblin Goon: This creature can't attack unless you control more creatures than defending player.
// This creature can't block unless you control more creatures than attacking player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_GOON,
        "Goblin Goon",
        "{3}{R}",
        &["Goblin", "Mutant"],
        6,
        6,
    )
    .with_ability(outnumbered(Restriction::CantAttack))
    .with_ability(outnumbered(Restriction::CantBlock))
}

/// "This creature can't [attack / block] unless you control more creatures
/// than [the other player]": in a two-player game the defending player as it
/// attacks, and the attacking player as it blocks, is its controller's
/// opponent (rules 508.1c, 509.1b).
fn outnumbered(restriction: Restriction) -> Ability {
    Ability::as_long_as(
        Condition::Not(Box::new(Condition::AmountAtLeast {
            amount: Amount::Minus(
                Box::new(count(creatures_you_control())),
                Box::new(count(opponents_creatures())),
            ),
            n: 1,
        })),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction,
        },
    )
}
