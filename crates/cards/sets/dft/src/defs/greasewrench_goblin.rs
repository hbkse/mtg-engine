use crate::helpers::*;
use crate::ids::GREASEWRENCH_GOBLIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Greasewrench Goblin: Exhaust — {2}{R}: Discard up to two cards, then draw that many cards. Put a +1/+1 counter on this creature. (Activate each exhaust ability only once.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREASEWRENCH_GOBLIN,
        "Greasewrench Goblin",
        "{R}",
        &["Goblin", "Artificer"],
        2,
        1,
    )
    .with_ability(
        Ability::exhaust(
            vec![mana("{2}{R}")],
            vec![],
            Effect::seq(vec![
                Effect::DiscardAnyNumber {
                    player: PlayerRef::Controller,
                    max: Some(Amount::Fixed(2)),
                }.named("discarded"),
                // "That many": the number discarded (608.2c).
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::named("discarded"),
                },
                Effect::plus_one_counters_on_self(1),
            ]),
            false,
        )
        .with_text("Exhaust — {2}{R}: Discard up to two cards, then draw that many cards. Put a +1/+1 counter on this creature."),
    )
}
