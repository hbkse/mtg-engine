use crate::helpers::*;
use crate::ids::MAKESHIFT_MANNEQUIN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Makeshift Mannequin: Return target creature card from your graveyard to the battlefield with a mannequin counter on it. For as long as that creature has a mannequin counter on it, it has "When this creature becomes the target of a spell or ability, sacrifice it."
pub fn card() -> CardDefinition {
    CardDefinition::instant(MAKESHIFT_MANNEQUIN, "Makeshift Mannequin", "{3}{B}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard())],
        Effect::seq(vec![
            // It enters with the counter (rule 122.6a).
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![(named("mannequin"), mtg_engine_core::effect::Amount::Fixed(1))],
            }.named("entered"),
            // Rule 611.2b: for as long as it has a mannequin counter.
            Effect::ForAsLongAs {
                condition: ForAsLongAs::Matches {
                    what: Objects::named("entered"),
                    filter: ObjectFilter::in_zone(FilterZone::Battlefield)
                        .with_type(CardType::Creature)
                        .with_counter(named("mannequin")),
                },
                effect: Box::new(Effect::gain_ability(
                    Objects::named("entered"),
                    Ability::triggered(
                        Trigger::targeted(ObjectFilter::attached_self(), Who::Any),
                        vec![],
                        Effect::sacrifice(Objects::This),
                    )
                    .with_text("When this creature becomes the target of a spell or ability, sacrifice it."),
                )),
            },
        ]),
    )
}
