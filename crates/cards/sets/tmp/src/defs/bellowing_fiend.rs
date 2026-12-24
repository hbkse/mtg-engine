use crate::ids::BELLOWING_FIEND;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Bellowing Fiend: Flying
// Whenever this creature deals damage to a creature, this creature deals 3 damage to that creature's controller and 3 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BELLOWING_FIEND,
        "Bellowing Fiend",
        "{4}{B}",
        &["Spirit"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            // Its controller is judged as it last existed.
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Creature,
            ),
            vec![],
            Effect::damage_at_once(
                Objects::This,
                vec![
                    (
                        DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
                        Amount::Fixed(3),
                    ),
                    (DamageTo::Players(PlayerRef::Controller), Amount::Fixed(3)),
                ],
            ),
        )
        .with_text("Whenever this creature deals damage to a creature, this creature deals 3 damage to that creature's controller and 3 damage to you."),
    )
}
