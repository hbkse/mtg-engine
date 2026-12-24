use crate::ids::VOLRATHS_DUNGEON;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Activator, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Volrath's Dungeon: Pay 5 life: Destroy this enchantment. Any player may activate this ability but only during their turn.
// Discard a card: Target player puts a card from their hand on top of their library. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(VOLRATHS_DUNGEON, "Volrath's Dungeon", "{2}{B}{B}")
        // Rule 602.1b: "their turn" is the turn of the player activating it.
        .with_ability(
            Ability::Activated(ActivatedAbility {
                activator: Activator::AnyPlayer,
                condition: Some(Condition::YourTurn),
                ..ActivatedAbility::new(
                    vec![Cost::PayLife(5)],
                    vec![],
                    Effect::Destroy(Objects::This),
                )
            })
            .with_text("Pay 5 life: Destroy this enchantment. Any player may activate this ability but only during their turn."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![Cost::DiscardCard],
                vec![TargetSpec::player()],
                Effect::ChooseCards {
                    chooser: PlayerRef::Target(0),
                    from: CardSource::HandOf(PlayerRef::Target(0)),
                    filter: ObjectFilter::card_in_hand(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::TopOfLibrary,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
            .with_text("Discard a card: Target player puts a card from their hand on top of their library. Activate only as a sorcery."),
        )
}
