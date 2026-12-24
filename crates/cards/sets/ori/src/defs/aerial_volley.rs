use crate::ids::AERIAL_VOLLEY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aerial Volley: Aerial Volley deals 3 damage divided as you choose among one, two, or three target creatures with flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AERIAL_VOLLEY, "Aerial Volley", "{G}").spell(
        // Rule 601.2d: the division is announced with the targets.
        vec![
            TargetSpec::object(ObjectFilter::creature().with_keyword(Keyword::Flying))
                .divided_among_at_most(3, 3),
        ],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Listings,
        },
    )
}
