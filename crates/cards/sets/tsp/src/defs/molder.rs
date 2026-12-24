use crate::ids::MOLDER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Molder: Destroy target artifact or enchantment with mana value X. It can't be regenerated. You gain X life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MOLDER, "Molder", "{X}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .with_type(CardType::Enchantment)
                .mana_value_amount(Amount::X),
        )],
        Effect::seq(vec![
            Effect::destroy_no_regeneration(Objects::Target(0)),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
        ]),
    )
}
