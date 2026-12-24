use crate::ids::FLICKER_OF_FATE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Flicker of Fate: Exile target creature or enchantment, then return it to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLICKER_OF_FATE, "Flicker of Fate", "{1}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().any_type(&[CardType::Creature, CardType::Enchantment]),
        )],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            Effect::PutOntoBattlefield {
                what: Objects::named("exiled"),
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        ]),
    )
}
