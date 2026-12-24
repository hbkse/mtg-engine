use crate::ids::TIME_LORD_REGENERATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Time Lord Regeneration: Until end of turn, target Time Lord you control gains "When this creature dies, reveal cards from the top of your library until you reveal a Time Lord creature card. Put that card onto the battlefield and the rest on the bottom of your library in a random order."
pub fn card() -> CardDefinition {
    CardDefinition::instant(TIME_LORD_REGENERATION, "Time Lord Regeneration", "{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().subtype("Time Lord").you_control(),
        )],
        Effect::gain_ability(
            Objects::Target(0),
            Ability::when_dies(Effect::RevealUntil {
                player: PlayerRef::Controller,
                filter: ObjectFilter::card_in_library()
                    .with_type(CardType::Creature)
                    .subtype("Time Lord"),
                destination: CardDestination::Battlefield,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                count: None,
                choose: None,
            })
            .with_text("When this creature dies, reveal cards from the top of your library until you reveal a Time Lord creature card. Put that card onto the battlefield and the rest on the bottom of your library in a random order."),
        ),
    )
}
