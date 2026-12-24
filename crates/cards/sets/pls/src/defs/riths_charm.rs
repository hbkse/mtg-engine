use crate::helpers::*;
use crate::ids::RITHS_CHARM;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{DamageShield, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Rith's Charm: Choose one —
// • Destroy target nonbasic land.
// • Create three 1/1 green Saproling creature tokens.
// • Prevent all damage a source of your choice would deal this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RITHS_CHARM, "Rith's Charm", "{R}{G}{W}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .not_supertype(Supertype::Basic),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![],
            Effect::create_tokens(token("inv", token_ids::SAPROLING), 3),
        ),
        (
            vec![],
            // Rule 609.7a: the source is chosen as the spell resolves.
            DamageShield::dealt_by(Objects::named("source"))
                .from_chosen_source(ObjectFilter::in_zone(FilterZone::Any)),
        ),
    ])
}
