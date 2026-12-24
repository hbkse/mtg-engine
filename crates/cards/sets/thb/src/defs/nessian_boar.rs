use crate::ids::NESSIAN_BOAR;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Nessian Boar: All creatures able to block this creature do so.
// Whenever this creature becomes blocked by a creature, that creature's controller draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NESSIAN_BOAR, "Nessian Boar", "{3}{G}{G}", &["Boar"], 10, 6)
        // Rule 509.1c: a requirement for every creature able to block it.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::AllAbleToBlockDoSo,
        }))
        .with_ability(
            Ability::triggered(
                // Rule 509.3d.
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached_self(),
                    each_creature: true,
                    by: None,
                },
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::ControllerOf(That::Triggering),
                    count: mtg_engine_core::effect::Amount::Fixed(1),
                },
            )
            .with_text("Whenever this creature becomes blocked by a creature, that creature's controller draws a card."),
        )
}
