use crate::helpers::permanent_card;
use crate::ids::ROAD_OF_RETURN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Road of Return: Choose one —
// • Return target permanent card from your graveyard to your hand.
// • Put your commander into your hand from the command zone.
// Entwine {2} (Choose both if you pay the entwine cost.)
pub fn card() -> CardDefinition {
    let commander = || {
        ObjectFilter::in_zone(FilterZone::Command)
            .commander()
            .you_own()
    };
    CardDefinition::sorcery(ROAD_OF_RETURN, "Road of Return", "{G}{G}")
        .with_ability(Ability::entwine("{2}"))
        .modal(vec![
            (
                vec![TargetSpec::object(
                    permanent_card(FilterZone::Graveyard).you_control(),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            ),
            (
                vec![],
                // Rule 903.3: outside a Commander game there is none. Of two
                // there, the player chooses one (the ruling).
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Matching(commander()),
                    filter: commander(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ),
        ])
}
