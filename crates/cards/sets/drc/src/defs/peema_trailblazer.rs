use crate::helpers::*;
use crate::ids::PEEMA_TRAILBLAZER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Peema Trailblazer: Trample
// Whenever this creature deals combat damage to a player, you get that many {E} (energy counters).
// Exhaust — Pay six {E}: Put two +1/+1 counters on this creature. Then draw cards equal to the greatest power among creatures you control. (Activate each exhaust ability only once.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PEEMA_TRAILBLAZER,
        "Peema Trailblazer",
        "{2}{G}",
        &["Elephant", "Warrior"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::energy(PlayerRef::Controller, Amount::EventAmount),
        )
        .with_text("Whenever this creature deals combat damage to a player, you get that many {E} (energy counters)."),
    )
    .with_ability(
        Ability::exhaust(
            vec![Cost::PayEnergy(6)],
            vec![],
            Effect::seq(vec![
                Effect::plus_one_counters_on_self(2),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Aggregate {
                        over: Objects::Matching(creatures_you_control()),
                        what: Aggregate::GreatestPower,
                    },
                },
            ]),
            false,
        )
        .with_text("Exhaust — Pay six {E}: Put two +1/+1 counters on this creature. Then draw cards equal to the greatest power among creatures you control."),
    )
}
