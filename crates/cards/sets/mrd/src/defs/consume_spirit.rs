use crate::ids::CONSUME_SPIRIT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Consume Spirit: Spend only black mana on X. Consume Spirit deals X damage
// to any target and you gain X life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CONSUME_SPIRIT, "Consume Spirit", "{X}{1}{B}")
        .with_ability(Ability::SpendOnlyColorOnX(Color::Black.into()))
        .spell(
            vec![TargetSpec::any_target()],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::X,
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::X,
                },
            ]),
        )
}
