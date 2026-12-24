use crate::helpers::*;
use crate::ids::TOWER_OF_MURMURS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Tower of Murmurs: {8}, {T}: Target player mills eight cards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TOWER_OF_MURMURS, "Tower of Murmurs", "{4}").with_ability(
        Ability::activated(
            vec![mana("{8}"), Cost::Tap],
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(8),
            },
        )
        .with_text("{8}, {T}: Target player mills eight cards."),
    )
}
