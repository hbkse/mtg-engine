use crate::ids::SAPPHIRE_CHARM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// Sapphire Charm: Choose one —
// • Target player draws a card at the beginning of the next turn's upkeep.
// • Target creature gains flying until end of turn.
// • Target creature an opponent controls phases out. (While it's phased out, it's treated as though it doesn't exist. It phases in before its controller untaps during their next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SAPPHIRE_CHARM, "Sapphire Charm", "{U}").modal(vec![
        (
            vec![TargetSpec::player()],
            Effect::delayed(
                DelayedAt::NextUpkeep,
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(1),
                },
            ),
        ),
        (
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        ),
        (
            vec![TargetSpec::creature().opponent_controls()],
            Effect::phase_out(Objects::Target(0)),
        ),
    ])
}
