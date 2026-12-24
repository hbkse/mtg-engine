use crate::helpers::*;
use crate::ids::OBSCURA_CHARM;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Obscura Charm: Choose one —
// • Return target multicolored permanent card with mana value 3 or less from your graveyard to the battlefield tapped.
// • Counter target instant or sorcery spell.
// • Destroy target creature or planeswalker with mana value 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OBSCURA_CHARM, "Obscura Charm", "{W}{U}{B}").modal(vec![
        (
            vec![TargetSpec::object(
                permanent_card(FilterZone::Graveyard)
                    .you_own()
                    .multicolored()
                    .max_mana_value(3),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: true,
                counters: vec![],
            },
        ),
        (
            vec![TargetSpec::object(instant_or_sorcery_spell())],
            Effect::counter(0),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .with_type(CardType::Planeswalker)
                    .max_mana_value(3),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
