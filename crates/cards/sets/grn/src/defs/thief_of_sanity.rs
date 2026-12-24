use crate::ids::THIEF_OF_SANITY;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayTerms, PlayUntil, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Thief of Sanity: Flying
// Whenever this creature deals combat damage to a player, look at the top three cards of that player's library, exile one of them face down, then put the rest into their graveyard. You may cast that card for as long as it remains exiled, and mana of any type can be spent to cast that spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THIEF_OF_SANITY,
        "Thief of Sanity",
        "{1}{U}{B}",
        &["Specter"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryOf {
                        of: PlayerRef::Triggering,
                        count: 3,
                    },
                    filter: ObjectFilter::in_zone(FilterZone::Library),
                    min: 1,
                    max: 1,
                    destination: CardDestination::ExileFaceDown,
                    rest: RestDestination::Graveyard,
                    together: vec![],
                }.named("taken"),
                Effect::MayPlay {
                    what: Objects::named("taken"),
                    choose: None,
                    until: PlayUntil::WhileExiled,
                    free: false,
                    cast_only: true,
                    terms: PlayTerms {
                        any_mana: true,
                        ..Default::default()
                    },
                },
            ]),
        )
        .with_text("Whenever this creature deals combat damage to a player, look at the top three cards of that player's library, exile one of them face down, then put the rest into their graveyard. You may cast that card for as long as it remains exiled, and mana of any type can be spent to cast that spell."),
    )
}
