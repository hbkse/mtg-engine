use crate::helpers::*;
use crate::ids::DREAMSHAPER_SHAMAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, Effect, PlayerRef, ResolutionCost, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Dreamshaper Shaman: At the beginning of your end step, you may pay {2}{R} and sacrifice a nonland permanent. If you do, reveal cards from the top of your library until you reveal a nonland permanent card. Put that card onto the battlefield and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREAMSHAPER_SHAMAN,
        "Dreamshaper Shaman",
        "{5}{R}",
        &["Minotaur", "Shaman"],
        5,
        4,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::your_end_step(),
            vec![],
            // Rule 118.12: both parts together, or neither.
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::ManaAndSacrifice {
                    mana: cost("{2}{R}"),
                    filter: nonland_permanent().you_control(),
                },
                then: Some(Box::new(Effect::RevealUntil {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_library().any_type(&[
                        CardType::Artifact,
                        CardType::Creature,
                        CardType::Enchantment,
                        CardType::Planeswalker,
                        CardType::Battle,
                    ]),
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    count: None,
                    choose: None,
                })),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your end step, you may pay {2}{R} and sacrifice a nonland permanent. If you do, reveal cards from the top of your library until you reveal a nonland permanent card. Put that card onto the battlefield and the rest on the bottom of your library in a random order."),
    )
}
