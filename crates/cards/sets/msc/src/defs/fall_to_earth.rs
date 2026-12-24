use crate::ids::FALL_TO_EARTH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Fall to Earth: Exile target creature. Each player gains 3 life.
// Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FALL_TO_EARTH, "Fall to Earth", "{4}{W}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::GainLife {
                    player: PlayerRef::EachPlayer,
                    amount: Amount::Fixed(3),
                },
            ]),
        )
        .with_ability(Ability::typecycling("Basic land", "{2}"))
}
