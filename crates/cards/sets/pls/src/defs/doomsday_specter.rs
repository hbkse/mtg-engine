use crate::helpers::*;
use crate::ids::DOOMSDAY_SPECTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Doomsday Specter: Flying
// When this creature enters, return a blue or black creature you control to its owner's hand.
// Whenever this creature deals combat damage to a player, look at that player's hand and choose a card from it. The player discards that card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOOMSDAY_SPECTER,
        "Doomsday Specter",
        "{2}{U}{B}",
        &["Specter"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            // Not targeted: chosen as it resolves (rule 608.2d).
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: creatures_you_control()
                    .color(Color::Blue)
                    .color(Color::Black),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }.named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
        ]))
        .with_text("When this creature enters, return a blue or black creature you control to its owner's hand."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Triggering),
                filter: ObjectFilter::card_in_hand(),
                min: 1,
                max: 1,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, look at that player's hand and choose a card from it. The player discards that card."),
    )
}
