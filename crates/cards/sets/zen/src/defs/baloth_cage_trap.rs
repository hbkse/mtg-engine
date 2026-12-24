use crate::helpers::*;
use crate::ids::BALOTH_CAGE_TRAP;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::EventKind;
use mtg_engine_core::event::Window;
use mtg_engine_core::target::*;

// Baloth Cage Trap: If an opponent had an artifact enter the battlefield under their control this turn, you may pay {1}{G} rather than pay this spell's mana cost.
// Create a 4/4 green Beast creature token.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BALOTH_CAGE_TRAP, "Baloth Cage Trap", "{3}{G}{G}")
        .with_subtypes(&["Trap"])
        .with_ability(Ability::AlternativeCost {
            cost: cost("{1}{G}"),
            condition: Some(Condition::Happened {
                event: EventFilter::new(EventKind::Entered).object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .opponent_controls(),
                ),
                window: Window::ThisTurn,
            }),
            additional: vec![],
            spend_only_mana_from: None,
        })
        .spell(
            vec![],
            Effect::create_tokens(token("zen", token_ids::BEAST_4_4_GREEN), 1),
        )
}
