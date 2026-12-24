use crate::helpers::*;
use crate::ids::VULSHOK_FACTORY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::ManaType;

// Vulshok Factory: {T}: Add {R}. Put a charge counter on this artifact.
// {2}{R}, {T}, Sacrifice this artifact: Create an X/X colorless Golem artifact creature token with haste, where X is the number of charge counters on Vulshok Factory. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(VULSHOK_FACTORY, "Vulshok Factory", "{2}{R}")
.with_ability(tap_mana_ability(Effect::seq(vec![
    Effect::add_mana(ManaType::Red),
    put_counters(Objects::This, named("charge"), 1),
])))
.with_ability(Ability::activated_sorcery(
    vec![mana("{2}{R}"), Cost::Tap, Cost::SacrificeThis],
    vec![],
    Effect::sized_tokens(
        token("onc", token_ids::GOLEM_X_X_COLORLESS_ARTIFACT_HASTE),
        Amount::Fixed(1),
        charge_counters(),
    ),
).with_text("{2}{R}, {T}, Sacrifice this artifact: Create an X/X colorless Golem artifact creature token with haste, where X is the number of charge counters on Vulshok Factory. Activate only as a sorcery."))
}
