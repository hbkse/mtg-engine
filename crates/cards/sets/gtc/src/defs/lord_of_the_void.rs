use crate::ids::LORD_OF_THE_VOID;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Lord of the Void: Flying
// Whenever this creature deals combat damage to a player, exile the top seven cards of that player's library, then put a creature card from among them onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LORD_OF_THE_VOID,
        "Lord of the Void",
        "{4}{B}{B}{B}",
        &["Demon"],
        7,
        7,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryOf {
                        of: PlayerRef::Triggering,
                        count: 7,
                    },
                    filter: ObjectFilter::in_zone(FilterZone::Library),
                    min: u32::MAX,
                    max: u32::MAX,
                    destination: CardDestination::Exile,
                    rest: RestDestination::Stay,
                    together: vec![],
                }.named("taken"),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Those(Objects::named("taken")),
                    filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        )
        .with_text("Whenever this creature deals combat damage to a player, exile the top seven cards of that player's library, then put a creature card from among them onto the battlefield under your control."),
    )
}
