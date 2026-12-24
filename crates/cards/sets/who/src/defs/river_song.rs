use crate::helpers::*;
use crate::ids::RIVER_SONG;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};

// River Song: Meet in Reverse — You draw cards from the bottom of your library rather than the top.
// Spoilers — Whenever an opponent scries, surveils, or searches their library, put a +1/+1 counter on River Song. Then River Song deals damage to that player equal to its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIVER_SONG,
        "River Song",
        "{1}{U}{R}",
        &["Human", "Time Lord", "Rogue"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::DrawFromBottom))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::scries(Who::Opponent),
                Trigger::surveils(Who::Opponent),
                Trigger::searches_library(Who::Opponent, true),
            ]),
            vec![],
            Effect::seq(vec![
                plus_one_counter(Objects::This),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    },
                },
            ]),
        )
        .with_text("Spoilers — Whenever an opponent scries, surveils, or searches their library, put a +1/+1 counter on River Song. Then River Song deals damage to that player equal to its power."),
    )
}
