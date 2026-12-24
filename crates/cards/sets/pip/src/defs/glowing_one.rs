use crate::ids::GLOWING_ONE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Glowing One: Deathtouch
// Whenever this creature deals combat damage to a player, they get four rad counters.
// Whenever a player mills a nonland card, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLOWING_ONE,
        "Glowing One",
        "{2}{G}",
        &["Zombie", "Mutant"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::rad_counters(PlayerRef::Triggering, 4),
        )
        .with_text(
            "Whenever this creature deals combat damage to a player, they get four rad counters.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::milled(
                Who::Any,
                ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land),
            )),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever a player mills a nonland card, you gain 1 life."),
    )
}
