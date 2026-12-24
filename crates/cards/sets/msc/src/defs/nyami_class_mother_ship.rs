use crate::helpers::*;
use crate::ids::NYAMI_CLASS_MOTHER_SHIP;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::FilterZone;

// N'Yami-Class Mother Ship: Flying, vigilance, haste
// Whenever this Vehicle deals combat damage to a player, look at the top card of your library. If it's a permanent card, you may put it onto the battlefield. If you don't put it onto the battlefield, put it into your hand.
// Crew 3
pub fn card() -> CardDefinition {
    CardDefinition::artifact(NYAMI_CLASS_MOTHER_SHIP, "N'Yami-Class Mother Ship", "{6}")
        .with_subtypes(&["Vehicle"])
        .with_pt(5, 7)
        .with_keywords(&[Flying, Vigilance, Haste])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(1),
                    filter: permanent_card(FilterZone::Library),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Hand,
                    together: vec![],
                },
            )
            .with_text("Whenever this Vehicle deals combat damage to a player, look at the top card of your library. If it's a permanent card, you may put it onto the battlefield. If you don't put it onto the battlefield, put it into your hand."),
        )
        .with_ability(Ability::crew(3))
}
