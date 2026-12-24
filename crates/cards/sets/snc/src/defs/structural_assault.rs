use crate::ids::STRUCTURAL_ASSAULT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Structural Assault: Destroy all artifacts, then Structural Assault deals damage to each creature equal to the number of artifacts that were put into graveyards from the battlefield this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STRUCTURAL_ASSAULT, "Structural Assault", "{3}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )),
            // The count is taken as the damage is dealt, after the
            // destroyed artifacts reached graveyards.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature()),
                amount: Amount::CountEvents {
                    event: EventFilter::new(EventKind::ZoneChange)
                        .from(FilterZone::Battlefield)
                        .to(FilterZone::Graveyard)
                        .object(
                            ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
                        ),
                    window: Window::ThisTurn,
                },
            },
        ]),
    )
}
