use crate::helpers::*;
use crate::ids::CURSE_OF_VENGEANCE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ControllerFilter;

// Curse of Vengeance: Enchant player
// Whenever enchanted player casts a spell, put a spite counter on this Aura.
// When enchanted player loses the game, you gain X life and draw X cards, where X is the number of spite counters on this Aura.
pub fn card() -> CardDefinition {
    let spite = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("spite")),
    };
    CardDefinition::aura_enchanting_player(
        CURSE_OF_VENGEANCE,
        "Curse of Vengeance",
        "{B}",
        ControllerFilter::Any,
    )
    .with_subtypes(&["Aura", "Curse"])
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::SpellCast)
                    .with(EventPredicate::PlayerIs(PlayerRef::EnchantedPlayer)),
            ),
            vec![],
            put_counters(Objects::This, named("spite"), 1),
        )
        .with_text("Whenever enchanted player casts a spell, put a spite counter on this Aura."),
    )
    .with_ability(
        Ability::triggered(
            // Rule 104.3.
            Trigger::On(
                EventFilter::new(EventKind::PlayerLost)
                    .with(EventPredicate::PlayerIs(PlayerRef::EnchantedPlayer)),
            ),
            vec![],
            Effect::seq(vec![
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: spite(),
                },
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: spite(),
                },
            ]),
        )
        .with_text(
            "When enchanted player loses the game, you gain X life and draw X cards, where X is the number of spite counters on this Aura.",
        ),
    )
}
