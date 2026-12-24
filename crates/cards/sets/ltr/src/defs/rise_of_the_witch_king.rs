use crate::helpers::*;
use crate::ids::RISE_OF_THE_WITCH_KING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Rise of the Witch-king: Each player sacrifices a creature of their choice. If you sacrificed a creature this way, you may return another permanent card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        RISE_OF_THE_WITCH_KING,
        "Rise of the Witch-king",
        "{2}{B}{G}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::EachPlayer,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            }
            .named("sacrificed"),
            Effect::when(
                Condition::YouSacrificedThisWay,
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Graveyard,
                    filter: permanent_card(FilterZone::Graveyard)
                        .you_control()
                        .other_than(Objects::named("sacrificed")),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ),
        ]),
    )
}
