use crate::helpers::*;
use crate::ids::VIRIDIAN_BETRAYERS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Viridian Betrayers: This creature has infect as long as an opponent is poisoned. (It deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIRIDIAN_BETRAYERS,
        "Viridian Betrayers",
        "{1}{G}{G}",
        &["Phyrexian", "Elf", "Warrior"],
        3,
        1,
    )
    .with_ability(self_static(
        // Rule 122.1f: poisoned means one or more poison counters.
        Condition::ForAnyPlayer {
            players: PlayerRef::EachOpponent,
            condition: Box::new(Condition::AmountAtLeast {
                amount: Amount::poison_counters(PlayerRef::ThatPlayer),
                n: 1,
            }),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Infect)),
        },
    ))
}
