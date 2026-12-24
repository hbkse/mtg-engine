use crate::helpers::*;
use crate::ids::DEATH_CLOUD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Death Cloud: Each player loses X life, discards X cards, sacrifices X creatures of their choice, then sacrifices X lands of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEATH_CLOUD, "Death Cloud", "{X}{B}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::LoseLife {
                player: PlayerRef::EachPlayer,
                amount: Amount::X,
            },
            Effect::Discard {
                player: PlayerRef::EachPlayer,
                count: Some(Amount::X),
            },
            Effect::PlayerSacrifices {
                player: PlayerRef::EachPlayer,
                filter: ObjectFilter::creature(),
                count: Amount::X,
            },
            Effect::PlayerSacrifices {
                player: PlayerRef::EachPlayer,
                filter: land(),
                count: Amount::X,
            },
        ]),
    )
}
