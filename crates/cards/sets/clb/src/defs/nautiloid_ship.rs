use crate::ids::NAUTILOID_SHIP;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nautiloid Ship: Flying
// When this Vehicle enters, exile target player's graveyard.
// Whenever this Vehicle deals combat damage to a player, you may put a creature card exiled with this Vehicle onto the battlefield under your control.
// Crew 3
pub fn card() -> CardDefinition {
    CardDefinition::artifact(NAUTILOID_SHIP, "Nautiloid Ship", "{4}")
        .with_subtypes(&["Vehicle"])
        .with_pt(5, 5)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::player()],
                // Rule 607.2a: linked to the ability below.
                Effect::ExileWithSource(Objects::Matching(
                    ObjectFilter::card_in_graveyard().controlled_by_target(0),
                )),
            )
            .with_text("When this Vehicle enters, exile target player's graveyard."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Matching(ObjectFilter::card_in_exile().exiled_with_source()),
                    filter: ObjectFilter::card_in_exile().with_type(CardType::Creature),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
            .with_text("Whenever this Vehicle deals combat damage to a player, you may put a creature card exiled with this Vehicle onto the battlefield under your control."),
        )
        .with_ability(Ability::crew(3))
}
