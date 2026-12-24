use crate::helpers::*;
use crate::ids::DECORATED_GRIFFIN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo, PlayerRef};

// Decorated Griffin: Flying
// {1}{W}: Prevent the next 1 combat damage that would be dealt to you this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DECORATED_GRIFFIN,
        "Decorated Griffin",
        "{4}{W}",
        &["Griffin"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![],
            DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                .next(Amount::Fixed(1))
                .combat()
                .effect(),
        )
        .with_text(
            "{1}{W}: Prevent the next 1 combat damage that would be dealt to you this turn.",
        ),
    )
}
