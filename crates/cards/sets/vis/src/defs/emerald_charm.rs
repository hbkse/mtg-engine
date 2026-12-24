use crate::ids::EMERALD_CHARM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Emerald Charm: Choose one —
// • Untap target permanent.
// • Destroy target non-Aura enchantment.
// • Target creature loses flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EMERALD_CHARM, "Emerald Charm", "{G}").modal(vec![
        (
            vec![TargetSpec::permanent()],
            Effect::Untap(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Enchantment)
                    .not_subtype("Aura"),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::creature()],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_keywords: vec![Keyword::Flying],
                    ..Default::default()
                }),
            ),
        ),
    ])
}
