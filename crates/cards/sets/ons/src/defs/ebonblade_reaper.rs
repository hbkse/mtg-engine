use crate::ids::EBONBLADE_REAPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Ebonblade Reaper: Whenever this creature attacks, you lose half your life, rounded up.
// Whenever this creature deals combat damage to a player, that player loses half their life, rounded up.
// Morph {3}{B}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EBONBLADE_REAPER,
        "Ebonblade Reaper",
        "{2}{B}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            loses_half(PlayerRef::Controller),
        )
        .with_text("Whenever this creature attacks, you lose half your life, rounded up."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            loses_half(PlayerRef::Triggering),
        )
        .with_text("Whenever this creature deals combat damage to a player, that player loses half their life, rounded up."),
    )
    .with_ability(Ability::morph("{3}{B}{B}"))
}

/// "[Player] loses half their life, rounded up" (rule 107.1a).
fn loses_half(player: PlayerRef) -> Effect {
    Effect::LoseLife {
        player,
        amount: Amount::Half {
            of: Box::new(Amount::LifeOf(player)),
            round_up: true,
        },
    }
}
