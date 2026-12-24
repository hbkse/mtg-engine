use crate::helpers::*;
use crate::ids::SHAMAN_OF_THE_GREAT_HUNT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Shaman of the Great Hunt: Haste
// Whenever a creature you control deals combat damage to a player, put a +1/+1 counter on it.
// Ferocious — {2}{G/U}{G/U}: Draw a card for each creature you control with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHAMAN_OF_THE_GREAT_HUNT, "Shaman of the Great Hunt", "{3}{R}", &["Orc", "Shaman"], 4, 2)
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(creatures_you_control(), Some(true), DamageRecipient::Player(Who::Any)),
            vec![],
            plus_one_counter(Objects::Triggering),
        )
        .with_text("Whenever a creature you control deals combat damage to a player, put a +1/+1 counter on it."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G/U}{G/U}")],
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Aggregate {
                    over: Objects::Matching(creatures_you_control().min_power(4)),
                    what: Aggregate::Count,
                },
            },
        )
        .with_text("Ferocious — {2}{G/U}{G/U}: Draw a card for each creature you control with power 4 or greater."),
    )
}
