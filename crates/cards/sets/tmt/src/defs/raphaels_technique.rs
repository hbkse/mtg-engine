use crate::ids::RAPHAELS_TECHNIQUE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Raphael's Technique: Sneak {2}{R} (You may cast this spell for {2}{R} if you also return an unblocked attacker you control to hand during the declare blockers step.)
// Each player may discard their hand and draw seven cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RAPHAELS_TECHNIQUE, "Raphael's Technique", "{4}{R}{R}")
        .with_ability(Ability::sneak("{2}{R}"))
        .spell(
            vec![],
            Effect::EachPlayerMay {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::seq(vec![
                    Effect::Discard {
                        player: PlayerRef::EachWhoDoes,
                        count: None,
                    },
                    Effect::DrawCards {
                        player: PlayerRef::EachWhoDoes,
                        count: Amount::Fixed(7),
                    },
                ])),
            },
        )
}
