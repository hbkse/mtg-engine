use crate::helpers::*;
use crate::ids::LONE_REVENANT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Lone Revenant: Hexproof (This creature can't be the target of spells or abilities your opponents control.)
// Whenever this creature deals combat damage to a player, if you control no other creatures, look at the top four cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LONE_REVENANT, "Lone Revenant", "{3}{U}{U}", &["Spirit"], 4, 4)
        .with_keywords(&[Keyword::Hexproof])
        .with_ability(
            Ability::triggered_if(
                Trigger::this_deals_combat_damage_to_player(),
                Condition::Not(Box::new(control_at_least(
                    creatures_you_control().other(),
                    1,
                ))),
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(4),
                    filter: ObjectFilter::card_in_library(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryAnyOrder,
                    together: vec![],
                },
            )
            .with_text("Whenever this creature deals combat damage to a player, if you control no other creatures, look at the top four cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order."),
        )
}
