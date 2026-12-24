use crate::helpers::*;
use crate::ids::CURSE_OF_ECHOES;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::target::ControllerFilter;

// Curse of Echoes: Enchant player
// Whenever enchanted player casts an instant or sorcery spell, each other player may copy that spell and may choose new targets for the copy they control.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(CURSE_OF_ECHOES, "Curse of Echoes", "{4}{U}", ControllerFilter::Any)
        .with_subtypes(&["Aura", "Curse"])
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::cast(Who::Any, instant_or_sorcery_spell())
                        .with(EventPredicate::PlayerIs(PlayerRef::EnchantedPlayer)),
                ),
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOtherThanTriggering,
                    effect: Box::new(Effect::ChosenBy {
                        chooser: PlayerRef::ThatPlayer,
                        effect: Box::new(Effect::Optional {
                            effect: Box::new(Effect::CopySpellBy {
                                spell: Objects::Triggering,
                                copier: PlayerRef::ThatPlayer,
                            }),
                        }),
                    }),
                },
            )
            .with_text("Whenever enchanted player casts an instant or sorcery spell, each other player may copy that spell and may choose new targets for the copy they control."),
        )
}
