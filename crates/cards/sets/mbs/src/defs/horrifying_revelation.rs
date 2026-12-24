use crate::helpers::*;
use crate::ids::HORRIFYING_REVELATION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Horrifying Revelation: Target player discards a card, then mills a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HORRIFYING_REVELATION, "Horrifying Revelation", "{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            discard_for(1, PlayerRef::Target(0)),
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(1),
            },
        ]),
    )
}
