use crate::ids::COMPELLING_ARGUMENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Compelling Argument: Target player mills five cards.
// Cycling {U} ({U}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(COMPELLING_ARGUMENT, "Compelling Argument", "{1}{U}")
        .spell(
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(5),
            },
        )
        .with_ability(Ability::cycling("{U}"))
}
