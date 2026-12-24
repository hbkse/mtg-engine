use crate::ids::BRAINGEYSER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Braingeyser: Target player draws X cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BRAINGEYSER, "Braingeyser", "{X}{U}{U}").spell(
        vec![TargetSpec::player()],
        Effect::DrawCards {
            player: PlayerRef::Target(0),
            count: Amount::X,
        },
    )
}
