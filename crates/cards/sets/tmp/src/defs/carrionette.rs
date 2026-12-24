use crate::helpers::*;
use crate::ids::CARRIONETTE;
use mtg_engine_core::ability::{Ability, ActivatedAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};

// Carrionette: {2}{B}{B}: Exile this card and target creature unless that creature's controller pays {2}. Activate only if this card is in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CARRIONETTE, "Carrionette", "{1}{B}", &["Skeleton"], 1, 1)
        // Rule 118.12: exiled as part of the effect, not as a cost.
        .with_ability(
            Ability::Activated(ActivatedAbility {
                from_graveyard: true,
                ..ActivatedAbility::new(
                    vec![mana("{2}{B}{B}")],
                    vec![TargetSpec::creature()],
                    Effect::PayOrElse {
                        payer: PlayerRef::ControllerOfTarget(0),
                        cost: ResolutionCost::Mana {
                            mana: cost("{2}"),
                            life: 0,
                        },
                        then: None,
                        otherwise: Some(Box::new(Effect::exile(Objects::Matching(
                            ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                                ObjectFilter::in_zone(FilterZone::Graveyard).this(),
                                ObjectFilter::permanent().with(Predicate::IsTarget(0)),
                            ]),
                        )))),
                    },
                )
            })
            .with_text("{2}{B}{B}: Exile this card and target creature unless that creature's controller pays {2}. Activate only if this card is in your graveyard."),
        )
}
