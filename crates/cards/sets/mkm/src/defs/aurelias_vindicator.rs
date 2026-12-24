use crate::ids::AURELIAS_VINDICATOR;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Aurelia's Vindicator: Flying, lifelink, ward {2}
// Disguise {X}{3}{W}
// When this creature is turned face up, exile up to X other target creatures from the battlefield and/or creature cards from graveyards.
// When this creature leaves the battlefield, return the exiled cards to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AURELIAS_VINDICATOR,
        "Aurelia's Vindicator",
        "{2}{W}{W}",
        &["Angel"],
        4,
        2,
    )
    .with_keywords(&[Flying, Lifelink])
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(Ability::disguise("{X}{3}{W}"))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            // Rule 702.168e: X is the X chosen as it was turned face up.
            vec![
                TargetSpec::object(ObjectFilter::in_zone(FilterZone::Any).other().any_of(vec![
                    ObjectFilter::creature(),
                    ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                ]))
                .up_to(Amount::X),
            ],
            // Rules 607.1, 607.2a: exiled "with" it, for its leaves ability.
            Effect::ExileWithSource(Objects::EachTarget),
        )
        .with_text("When this creature is turned face up, exile up to X other target creatures from the battlefield and/or creature cards from graveyards."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::ReturnToHand(Objects::ExiledWithThis),
        )
        .with_text("When this creature leaves the battlefield, return the exiled cards to their owners' hands."),
    )
}
