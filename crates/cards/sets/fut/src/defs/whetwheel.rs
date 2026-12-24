use crate::helpers::*;
use crate::ids::WHETWHEEL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Whetwheel: {X}{X}, {T}: Target player mills X cards.
// Morph {3} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WHETWHEEL, "Whetwheel", "{4}")
        .with_ability(
            Ability::activated(
                vec![mana("{X}{X}"), Cost::Tap],
                vec![TargetSpec::player()],
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::X,
                },
            )
            .with_text("{X}{X}, {T}: Target player mills X cards."),
        )
        .with_ability(Ability::morph("{3}"))
}
