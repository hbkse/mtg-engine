use crate::ids::FIERY_JUSTICE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Fiery Justice: Fiery Justice deals 5 damage divided as you choose among any number of targets. Target opponent gains 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FIERY_JUSTICE, "Fiery Justice", "{R}{G}{W}").spell(
        // The any-number spec must be the last one: the opponent is chosen
        // first (a separate "target", rule 115.3).
        vec![
            TargetSpec::opponent(),
            TargetSpec::any_target().divided(5).separate_word(),
        ],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTargetFrom(1),
                amount: Amount::Listings,
            },
            Effect::GainLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(5),
            },
        ]),
    )
}
