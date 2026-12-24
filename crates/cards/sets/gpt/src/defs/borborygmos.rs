use crate::helpers::*;
use crate::ids::BORBORYGMOS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Borborygmos: Trample
// Whenever Borborygmos deals combat damage to a player, put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BORBORYGMOS,
        "Borborygmos",
        "{3}{R}{R}{G}{G}",
        &["Cyclops"],
        6,
        7,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::PutCounters {
                on: Objects::Matching(creatures_you_control()),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever Borborygmos deals combat damage to a player, put a +1/+1 counter on each creature you control."),
    )
}
