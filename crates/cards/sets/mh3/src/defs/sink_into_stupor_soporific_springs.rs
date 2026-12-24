use crate::helpers::*;
use crate::ids::SINK_INTO_STUPOR_SOPORIFIC_SPRINGS;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Sink into Stupor: Return target spell or nonland permanent an opponent controls to its owner's hand.
// // Soporific Springs: As this land enters, you may pay 3 life. If you don't, it enters tapped.
// {T}: Add {U}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        SINK_INTO_STUPOR_SOPORIFIC_SPRINGS,
        "Sink into Stupor",
        "{1}{U}{U}",
    )
    .spell(
        vec![TargetSpec::object(
            ObjectFilter::in_zone(FilterZone::Any)
                .any_of(vec![ObjectFilter::spell(), nonland_permanent()])
                .opponent_controls(),
        )],
        Effect::ReturnToHand(Objects::Target(0)),
    )
    .with_modal_back_face(
        CardDefinition::land(SINK_INTO_STUPOR_SOPORIFIC_SPRINGS, "Soporific Springs")
            .with_ability(Ability::as_enters_choose(
                EnterChoiceKind::PayLifeOrEnterTapped(3),
            ))
            .with_ability(Ability::tap_for_mana(ManaType::Blue)),
    )
}
