use crate::ids::CURSE_OF_OBLIVION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Curse of Oblivion: Enchant player
// At the beginning of enchanted player's upkeep, that player exiles two cards from their graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        CURSE_OF_OBLIVION,
        "Curse of Oblivion",
        "{3}{B}",
        ControllerFilter::Any,
    )
    .with_subtypes(&["Aura", "Curse"])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins_of(Step::Upkeep, PlayerRef::EnchantedPlayer),
            vec![],
            // The enchanted player chooses which two cards.
            Effect::ChosenBy {
                chooser: PlayerRef::EnchantedPlayer,
                effect: Box::new(Effect::ChooseCards {
                    chooser: PlayerRef::EnchantedPlayer,
                    from: CardSource::GraveyardOf(PlayerRef::EnchantedPlayer),
                    filter: ObjectFilter::card_in_graveyard(),
                    min: 2,
                    max: 2,
                    destination: CardDestination::Exile,
                    rest: RestDestination::Stay,
                    together: vec![],
                }),
            },
        )
        .with_text("At the beginning of enchanted player's upkeep, that player exiles two cards from their graveyard."),
    )
}
