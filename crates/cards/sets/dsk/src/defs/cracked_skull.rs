use crate::ids::CRACKED_SKULL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Cracked Skull: Enchant creature
// When this Aura enters, look at target player's hand. You may choose a nonland card from it. That player discards that card.
// When enchanted creature is dealt damage, destroy it.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CRACKED_SKULL,
        "Cracked Skull",
        "{2}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::look_at_hand(ControllerFilter::TargetPlayer(0)),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Target(0)),
                    filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Graveyard,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        )
        .with_text("When this Aura enters, look at target player's hand. You may choose a nonland card from it. That player discards that card."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached()),
            vec![],
            Effect::Destroy(Objects::Triggering),
        )
        .with_text("When enchanted creature is dealt damage, destroy it."),
    )
}
