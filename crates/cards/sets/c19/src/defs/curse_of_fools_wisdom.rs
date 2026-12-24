use crate::helpers::*;
use crate::ids::CURSE_OF_FOOLS_WISDOM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Curse of Fool's Wisdom: Enchant player
// Whenever enchanted player draws a card, they lose 2 life and you gain 2 life.
// Madness {3}{B} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        CURSE_OF_FOOLS_WISDOM,
        "Curse of Fool's Wisdom",
        "{4}{B}{B}",
        ControllerFilter::Any,
    )
    .with_subtypes(&["Aura", "Curse"])
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Drew)
                    .with(EventPredicate::PlayerIs(PlayerRef::EnchantedPlayer)),
            ),
            vec![],
            Effect::seq(vec![lose(2, PlayerRef::Triggering), Effect::gain_life(2)]),
        )
        .with_text("Whenever enchanted player draws a card, they lose 2 life and you gain 2 life."),
    )
    .with_ability(Ability::madness("{3}{B}"))
}
