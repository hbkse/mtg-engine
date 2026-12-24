use crate::ids::DROWNED_SECRETS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Drowned Secrets: Whenever you cast a blue spell, target player mills two cards.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DROWNED_SECRETS, "Drowned Secrets", "{1}{U}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().color(Color::Blue)),
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
        )
        .with_text("Whenever you cast a blue spell, target player mills two cards."),
    )
}
