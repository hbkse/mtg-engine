use crate::helpers::*;
use crate::ids::RUNEFLARE_TRAP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::*;

// Runeflare Trap: If an opponent drew three or more cards this turn, you may pay {R} rather than pay this spell's mana cost.
// Runeflare Trap deals damage to target player equal to the number of cards in that player's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RUNEFLARE_TRAP, "Runeflare Trap", "{4}{R}{R}")
        .with_subtypes(&["Trap"])
        .with_ability(Ability::AlternativeCost {
            cost: cost("{R}"),
            condition: Some(Condition::AmountAtLeast {
                amount: Amount::count_this_turn(EventFilter::drew(Who::Opponent)),
                n: 3,
            }),
            additional: vec![],
            spend_only_mana_from: None,
        })
        .spell(
            vec![TargetSpec::player()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(
                    ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0)),
                ),
            },
        )
}
