use crate::ids::KISS_OF_THE_AMESHA;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Kiss of the Amesha: Target player gains 7 life and draws two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(KISS_OF_THE_AMESHA, "Kiss of the Amesha", "{4}{W}{U}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::GainLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(7),
            },
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
        ]),
    )
}
