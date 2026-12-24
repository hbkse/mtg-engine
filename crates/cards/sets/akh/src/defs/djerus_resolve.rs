use crate::ids::DJERUS_RESOLVE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Djeru's Resolve: Untap target creature. Prevent all damage that would be dealt to it this turn.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DJERUS_RESOLVE, "Djeru's Resolve", "{W}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Untap(Objects::Target(0)),
                // Rule 615.1a.
                DamageShield::to(DamageTo::Target(0)).effect(),
            ]),
        )
        .with_ability(Ability::cycling("{2}"))
}
