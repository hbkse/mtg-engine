use crate::ids::ASSASSINS_STRIKE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Assassin's Strike: Destroy target creature. Its controller discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ASSASSINS_STRIKE, "Assassin's Strike", "{4}{B}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::Discard {
                player: PlayerRef::ControllerOfTarget(0),
                count: Some(Amount::Fixed(1)),
            },
        ]),
    )
}
