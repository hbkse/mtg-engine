use crate::ids::RELIC_BIND;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Relic Bind: Enchant artifact an opponent controls
// Whenever enchanted artifact becomes tapped, choose one —
// • This Aura deals 1 damage to target player or planeswalker.
// • Target player gains 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        RELIC_BIND,
        "Relic Bind",
        "{2}{U}",
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .opponent_controls(),
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::becomes_tapped(ObjectFilter::attached()),
            None,
            vec![
                (vec![TargetSpec::player_or_planeswalker()], Effect::damage(1, 0)),
                (
                    vec![TargetSpec::player()],
                    Effect::GainLife {
                        player: PlayerRef::Target(0),
                        amount: Amount::Fixed(1),
                    },
                ),
            ],
            false,
        )
        .with_text("Whenever enchanted artifact becomes tapped, choose one —\n• This Aura deals 1 damage to target player or planeswalker.\n• Target player gains 1 life."),
    )
}
