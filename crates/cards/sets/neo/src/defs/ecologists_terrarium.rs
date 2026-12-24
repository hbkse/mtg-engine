use crate::helpers::*;
use crate::ids::ECOLOGISTS_TERRARIUM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ecologist's Terrarium: When this artifact enters, you may search your library for a basic land card, reveal it, put it into your hand, then shuffle.
// {2}, {T}, Sacrifice this artifact: Put a +1/+1 counter on target creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ECOLOGISTS_TERRARIUM, "Ecologist's Terrarium", "{2}")
        .with_ability(
            Ability::when_enters(Effect::Optional {
                effect: Box::new(search_basic_lands(1, CardDestination::Hand)),
            })
            .with_text("When this artifact enters, you may search your library for a basic land card, reveal it, put it into your hand, then shuffle."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::creature()],
                plus_one_counter_on(Objects::Target(0)),
            )
            .with_text("{2}, {T}, Sacrifice this artifact: Put a +1/+1 counter on target creature. Activate only as a sorcery."),
        )
}
