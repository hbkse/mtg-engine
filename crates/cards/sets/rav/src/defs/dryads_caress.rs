use crate::helpers::*;
use crate::ids::DRYADS_CARESS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Dryad's Caress: You gain 1 life for each creature on the battlefield. If {W} was spent to cast this spell, untap all creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DRYADS_CARESS, "Dryad's Caress", "{4}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: count(ObjectFilter::creature()),
            },
            Effect::when(
                spent(ManaType::White),
                Effect::Untap(Objects::Matching(creatures_you_control())),
            ),
        ]),
    )
}
