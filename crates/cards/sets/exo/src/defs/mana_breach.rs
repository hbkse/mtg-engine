use crate::ids::MANA_BREACH;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Mana Breach: Whenever a player casts a spell, that player returns a land they control to its owner's hand.
pub fn card() -> CardDefinition {
    // The caster chooses the land (rule 608.2d).
    CardDefinition::enchantment(MANA_BREACH, "Mana Breach", "{2}{U}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell()),
            vec![],
            Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::Triggering,
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .controlled_by(ControllerFilter::TriggeringPlayer),
                    1,
                ).named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
            ]),
        )
        .with_text("Whenever a player casts a spell, that player returns a land they control to its owner's hand."),
    )
}
