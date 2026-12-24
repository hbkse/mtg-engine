use crate::helpers::*;
use crate::ids::ZOMBIE_BOA;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Zombie Boa: {1}{B}: Choose a color. Whenever this creature becomes blocked by a creature of that color this turn, destroy that creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZOMBIE_BOA, "Zombie Boa", "{4}{B}", &["Zombie", "Snake"], 3, 3).with_ability(
        Ability::activated_sorcery(
            vec![mana("{1}{B}")],
            vec![],
            Effect::seq(vec![
                Effect::ChooseColor,
                // Rule 603.7c: the color is fixed as this resolves. Rule
                // 509.3d.
                Effect::delayed(
                    DelayedAt::WheneverThisTurn(Box::new(Trigger::BecomesBlocked {
                        what: ObjectFilter::attached_self(),
                        each_creature: true,
                        by: Some(ObjectFilter::creature().chosen_color()),
                    })),
                    Effect::Destroy(Objects::Triggering),
                ),
            ]),
        )
        .with_text("{1}{B}: Choose a color. Whenever this creature becomes blocked by a creature of that color this turn, destroy that creature. Activate only as a sorcery."),
    )
}
