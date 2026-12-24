use crate::ids::SYLVAN_BOUNTY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Sylvan Bounty: Target player gains 8 life.
// Basic landcycling {1}{G} ({1}{G}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SYLVAN_BOUNTY, "Sylvan Bounty", "{5}{G}")
        .spell(
            vec![TargetSpec::player()],
            Effect::GainLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(8),
            },
        )
        .with_ability(Ability::typecycling("Basic land", "{1}{G}"))
}
