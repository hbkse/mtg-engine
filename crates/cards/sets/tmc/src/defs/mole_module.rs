use crate::helpers::*;
use crate::ids::MOLE_MODULE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::FilterZone;

// Mole Module: Menace
// Whenever this Vehicle deals combat damage to a player, mill four cards. You may put a permanent card from among them onto the battlefield.
// Crew 2
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MOLE_MODULE, "Mole Module", "{5}")
        .with_subtypes(&["Vehicle"])
        .with_pt(6, 6)
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(4),
                    }
                    .named("milled"),
                    // Rule 701.17c: the milled cards, wherever they went.
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::Those(Objects::named("milled")),
                        filter: permanent_card(FilterZone::Any),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                ]),
            )
            .with_text("Whenever this Vehicle deals combat damage to a player, mill four cards. You may put a permanent card from among them onto the battlefield."),
        )
        .with_ability(Ability::crew(2))
}
