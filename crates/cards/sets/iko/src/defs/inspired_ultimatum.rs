use crate::ids::INSPIRED_ULTIMATUM;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Inspired Ultimatum: Target player gains 5 life, Inspired Ultimatum deals 5 damage to any target, then you draw five cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        INSPIRED_ULTIMATUM,
        "Inspired Ultimatum",
        "{U}{U}{R}{R}{R}{W}{W}",
    )
    .spell(
        vec![
            TargetSpec::player(),
            TargetSpec::any_target().separate_word(),
        ],
        Effect::seq(vec![
            Effect::GainLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(5),
            },
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(1),
                amount: Amount::Fixed(5),
            },
            Effect::draw(5),
        ]),
    )
}
